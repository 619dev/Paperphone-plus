use super::*;
use axum::{
    body::{to_bytes, Body},
    http::Request,
    Router,
};
use ring::signature::KeyPair;
use std::sync::Arc;
use tower::ServiceExt;

async fn request(app: &Router, path: &str, token: &str, body: Value) -> (StatusCode, Value) {
    let req = Request::builder()
        .uri(path)
        .method(if path == "/admin/api/directory" {
            "GET"
        } else if path == "/users/keys" {
            "PUT"
        } else {
            "POST"
        })
        .header("Authorization", format!("Bearer {token}"))
        .header("Content-Type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    (
        resp.status(),
        serde_json::from_slice(&to_bytes(resp.into_body(), usize::MAX).await.unwrap()).unwrap(),
    )
}

fn candidate(reset: &Value, n: u8) -> Value {
    let signing = ring::signature::Ed25519KeyPair::from_seed_unchecked(&[n; 32]).unwrap();
    json!({"reset_id":reset,"ik_pub":URL_SAFE_NO_PAD.encode([n;32]),
        "kem_pub":URL_SAFE_NO_PAD.encode(signing.public_key()),
        "spk_pub":URL_SAFE_NO_PAD.encode([4;32]),"spk_sig":URL_SAFE_NO_PAD.encode(signing.sign(&[4;32])),
        "prekeys":(0..20u8).map(|i|json!({"key_id":i,"opk_pub":URL_SAFE_NO_PAD.encode([i+1;32])})).collect::<Vec<_>>()})
}

#[tokio::test]
#[ignore = "requires isolated PP_GROUP_TEST_MYSQL_SOCKET"]
async fn single_account_repair() {
    let options = sqlx::mysql::MySqlConnectOptions::new()
        .socket(std::env::var("PP_GROUP_TEST_MYSQL_SOCKET").unwrap())
        .username("root");
    let admin = sqlx::MySqlPool::connect_with(options.clone())
        .await
        .unwrap();
    let name = format!("pp_repair_{}", uuid::Uuid::new_v4().simple());
    sqlx::query(&format!("CREATE DATABASE {name}"))
        .execute(&admin)
        .await
        .unwrap();
    let db = sqlx::MySqlPool::connect_with(options.database(&name))
        .await
        .unwrap();
    crate::db::mysql::run_schema(&db).await;
    crate::db::mysql::run_schema(&db).await;
    let mut config = crate::config::Config::from_env();
    config.admin_password = "test".into();
    let state = Arc::new(AppState {
        db: db.clone(),
        redis: crate::db::redis::create_redis_pool(&config),
        config,
        ws_clients: Default::default(),
        federation: Default::default(),
    });
    let app = Router::new()
        .nest("/admin", crate::routes::admin::router())
        .nest("/auth", crate::routes::auth::router())
        .nest("/totp", crate::routes::totp::router())
        .nest("/users", crate::routes::users::router())
        .with_state(state);
    let (_, a) = request(&app, "/admin/api/login", "", json!({"password":"test"})).await;
    let token = a["token"].as_str().unwrap();
    let (status,user)=request(&app,"/auth/register","",json!({"username":"alice","password":"sample-password","ik_pub":"old","spk_pub":"spk","spk_sig":"sig","kem_pub":"sign","prekeys":[{"key_id":0,"opk_pub":"old"}]})).await;
    assert!(status.is_success(), "{user}");
    let id = user["user"]["id"].as_str().unwrap();
    sqlx::query("INSERT INTO users (id,username,nickname,password,ik_pub,spk_pub,spk_sig,kem_pub) VALUES ('b','bob','bob','unused','other','spk','sig','sign')").execute(&db).await.unwrap();
    sqlx::query("INSERT INTO `groups` (id,name,owner_id) VALUES ('g','group',?)")
        .bind(id)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO group_members(group_id,user_id) VALUES ('g',?)")
        .bind(id)
        .execute(&db)
        .await
        .unwrap();
    let path = format!("/admin/api/users/{id}/reset-keys");
    let confirm = json!({"username":"alice"});
    assert_eq!(request(&app, &path, "", confirm.clone()).await.0, 401);
    assert_eq!(
        request(&app, &path, token, json!({"username":"bob"}))
            .await
            .0,
        409
    );
    assert_eq!(request(&app, &path, token, confirm.clone()).await.0, 200);
    assert_eq!(request(&app, &path, token, confirm).await.0, 409);
    assert_eq!(
        sqlx::query_scalar::<_, String>("SELECT ik_pub FROM users WHERE id='b'")
            .fetch_one(&db)
            .await
            .unwrap(),
        "other"
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM prekeys")
            .fetch_one(&db)
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        request(
            &app,
            "/auth/refresh",
            "",
            json!({"refresh_token":user["refresh_token"]})
        )
        .await
        .0,
        401
    );
    let mut login = json!({"username":"alice","password":"sample-password"});
    assert_eq!(request(&app, "/auth/login", "", login.clone()).await.0, 426);
    login["supports_key_repair"] = json!(true);
    let (_, result) = request(&app, "/auth/login", "", login.clone()).await;
    let generation = &result["key_challenge"]["reset_id"];
    assert!(generation.is_string(), "{result}");
    let mut invalid = candidate(generation, 1);
    invalid["spk_sig"] = json!("bad");
    login["key_repair"] = invalid;
    assert_eq!(request(&app, "/auth/login", "", login.clone()).await.0, 409);
    login["key_repair"] = candidate(generation, 2);
    let mut other = login.clone();
    other["key_repair"] = candidate(generation, 3);
    let (left, right) = tokio::join!(
        request(&app, "/auth/login", "", login),
        request(&app, "/auth/login", "", other)
    );
    let (ok, failed) = if left.0 == 200 {
        (left, right)
    } else {
        (right, left)
    };
    assert_eq!(ok.0, 200, "{ok:?}");
    assert_eq!(failed.0, 409);
    assert_eq!(
        request(
            &app,
            "/users/keys",
            ok.1["token"].as_str().unwrap(),
            candidate(generation, 8)
        )
        .await
        .0,
        409
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM prekeys")
            .fetch_one(&db)
            .await
            .unwrap(),
        20
    );
    assert_eq!(
        sqlx::query_scalar::<_, u32>("SELECT key_epoch FROM `groups` WHERE id='g'")
            .fetch_one(&db)
            .await
            .unwrap(),
        2
    );
    let secret = totp_rs::Secret::Raw(vec![7; 20]).to_encoded().to_string();
    sqlx::query("INSERT INTO user_totp(user_id,totp_secret,enabled) VALUES(?,?,1)")
        .bind(id)
        .bind(secret)
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(
        request(&app, &path, token, json!({"username":"alice"}))
            .await
            .0,
        200
    );
    let (status, list) = request(&app, "/admin/api/directory", token, json!({})).await;
    assert_eq!(status, 200, "{list}");
    assert!(list["users"]
        .as_array()
        .unwrap()
        .iter()
        .any(|u| u["id"] == id && u["reset_pending"] == true));
    let mut login =
        json!({"username":"alice","password":"sample-password","supports_key_repair":true});
    let (_, challenge) = request(&app, "/auth/login", "", login.clone()).await;
    let fresh = &challenge["key_challenge"]["reset_id"];
    assert_ne!(fresh, generation);
    login["key_repair"] = candidate(fresh, 9);
    let (_, second) = request(&app, "/auth/login", "", login.clone()).await;
    assert_eq!(second["requires_2fa"], true);
    let mut verify = json!({"login_token":second["login_token"],"code":"invalid","key_repair":login["key_repair"]});
    assert_eq!(
        request(&app, "/totp/verify", "", verify.clone()).await.0,
        401
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM prekeys")
            .fetch_one(&db)
            .await
            .unwrap(),
        0
    );
    verify["code"] = json!(crate::routes::totp::make_totp(vec![7; 20], "alice")
        .unwrap()
        .generate_current()
        .unwrap());
    let (status, response) = request(&app, "/totp/verify", "", verify).await;
    assert_eq!(status, 200, "{response}");
    assert_eq!(response["user"]["ik_pub"], login["key_repair"]["ik_pub"]);
    db.close().await;
    sqlx::query(&format!("DROP DATABASE {name}"))
        .execute(&admin)
        .await
        .unwrap();
}
