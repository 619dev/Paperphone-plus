pub const ADMIN_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>PaperPhonePlus Admin</title>
<style>
*{margin:0;padding:0;box-sizing:border-box}
:root,html[data-theme="dark"]{--bg:#0a0a0f;--bg2:#12121a;--bg3:#1a1a28;--card:#16162a;--border:#2a2a40;--text:#e8e8f0;--text2:#8888a0;--accent:#6366f1;--accent2:#818cf8;--danger:#ef4444;--success:#22c55e;--warn:#f59e0b;--radius:12px}
html[data-theme="light"]{--bg:#f5f5fa;--bg2:#eeeef5;--bg3:#e4e4ed;--card:#ffffff;--border:#d0d0dd;--text:#1a1a2e;--text2:#5a5a78;--accent:#4f46e5;--accent2:#6366f1;--danger:#dc2626;--success:#16a34a;--warn:#d97706}
body{font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;background:var(--bg);color:var(--text);min-height:100vh;transition:background .3s,color .3s}
.theme-btn{padding:6px 14px;border-radius:8px;border:1px solid var(--border);background:transparent;color:var(--text2);font-size:16px;cursor:pointer;transition:.2s;line-height:1}
.theme-btn:hover{border-color:var(--accent);color:var(--accent)}
.login-wrap{display:flex;align-items:center;justify-content:center;min-height:100vh;padding:20px}
.login-box{background:var(--card);border:1px solid var(--border);border-radius:16px;padding:40px;width:100%;max-width:380px;text-align:center;backdrop-filter:blur(20px)}
.login-box h1{font-size:24px;margin-bottom:8px;background:linear-gradient(135deg,var(--accent),var(--accent2));-webkit-background-clip:text;-webkit-text-fill-color:transparent}
.login-box p{color:var(--text2);font-size:13px;margin-bottom:24px}
.input{width:100%;padding:12px 16px;border-radius:var(--radius);border:1px solid var(--border);background:var(--bg2);color:var(--text);font-size:14px;outline:none;transition:.2s}
.input:focus{border-color:var(--accent)}
.btn{padding:12px 24px;border-radius:var(--radius);border:none;font-size:14px;font-weight:600;cursor:pointer;transition:.2s;width:100%}
.btn-primary{background:linear-gradient(135deg,var(--accent),var(--accent2));color:#fff}
.btn-primary:hover{opacity:.9;transform:translateY(-1px)}
.btn-danger{background:var(--danger);color:#fff}
.btn-success{background:var(--success);color:#fff}
.btn-warn{background:var(--warn);color:#000}
.btn-sm{padding:6px 14px;font-size:12px;width:auto;border-radius:8px}
.btn:disabled{opacity:.5;cursor:not-allowed}
.err{color:var(--danger);font-size:13px;margin-top:8px}
.app{display:none}
.header{background:var(--bg2);border-bottom:1px solid var(--border);padding:12px 20px;display:flex;align-items:center;gap:16px;position:sticky;top:0;z-index:10;backdrop-filter:blur(10px)}
.header h1{font-size:18px;flex:1;background:linear-gradient(135deg,var(--accent),var(--accent2));-webkit-background-clip:text;-webkit-text-fill-color:transparent}
.lang-sel{padding:6px 10px;border-radius:8px;border:1px solid var(--border);background:var(--bg3);color:var(--text);font-size:12px;cursor:pointer}
.logout-btn{padding:6px 14px;border-radius:8px;border:1px solid var(--border);background:transparent;color:var(--text2);font-size:12px;cursor:pointer}
.logout-btn:hover{border-color:var(--danger);color:var(--danger)}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:12px;padding:20px;max-width:1200px;margin:0 auto}
.stat-card{background:var(--card);border:1px solid var(--border);border-radius:var(--radius);padding:20px;text-align:center}
.stat-card .num{font-size:32px;font-weight:700;background:linear-gradient(135deg,var(--accent),var(--accent2));-webkit-background-clip:text;-webkit-text-fill-color:transparent}
.stat-card .label{font-size:12px;color:var(--text2);margin-top:4px}
.filters{padding:0 20px;max-width:1200px;margin:16px auto;display:flex;gap:8px;flex-wrap:wrap}
.filter-btn{padding:8px 16px;border-radius:20px;border:1px solid var(--border);background:transparent;color:var(--text2);font-size:13px;cursor:pointer;transition:.2s}
.filter-btn.active{background:var(--accent);color:#fff;border-color:var(--accent)}
.reports{padding:0 20px 40px;max-width:1200px;margin:0 auto}
.report-card{background:var(--card);border:1px solid var(--border);border-radius:var(--radius);padding:16px;margin-top:12px;transition:.2s}
.report-card:hover{border-color:var(--accent);transform:translateY(-1px)}
.report-head{display:flex;justify-content:space-between;align-items:flex-start;gap:12px;flex-wrap:wrap}
.report-meta{font-size:12px;color:var(--text2);display:flex;gap:12px;flex-wrap:wrap;margin-top:6px}
.badge{padding:3px 8px;border-radius:6px;font-size:11px;font-weight:600;display:inline-block}
.badge-pending{background:rgba(245,158,11,.15);color:var(--warn)}
.badge-reviewed{background:rgba(34,197,94,.15);color:var(--success)}
.badge-dismissed{background:rgba(136,136,160,.15);color:var(--text2)}
.badge-type{background:rgba(99,102,241,.15);color:var(--accent2)}
.report-detail{margin-top:8px;padding:10px 12px;background:var(--bg2);border-radius:8px;font-size:13px;color:var(--text2)}
.report-actions{display:flex;gap:8px;margin-top:12px;flex-wrap:wrap}
.empty{text-align:center;padding:60px 20px;color:var(--text2)}
.preview-toggle{padding:6px 14px;font-size:12px;width:auto;border-radius:8px;border:1px solid var(--accent);background:transparent;color:var(--accent2);cursor:pointer;transition:.2s}
.preview-toggle:hover{background:rgba(99,102,241,.15)}
.content-preview{margin-top:12px;padding:16px;background:var(--bg);border:1px solid var(--border);border-radius:var(--radius);display:none}
.content-preview.open{display:block}
.preview-author{display:flex;align-items:center;gap:10px;margin-bottom:12px;padding-bottom:12px;border-bottom:1px solid var(--border)}
.preview-avatar{width:40px;height:40px;border-radius:50%;object-fit:cover;background:var(--bg3);flex-shrink:0}
.preview-avatar-placeholder{width:40px;height:40px;border-radius:50%;background:var(--bg3);display:flex;align-items:center;justify-content:center;font-size:18px;flex-shrink:0}
.preview-author-info{flex:1}
.preview-author-name{font-weight:600;font-size:14px}
.preview-author-id{font-size:11px;color:var(--text2);word-break:break-all}
.preview-text{font-size:14px;line-height:1.6;margin-bottom:12px;white-space:pre-wrap;word-break:break-word}
.preview-media{display:grid;grid-template-columns:repeat(auto-fill,minmax(150px,1fr));gap:8px;margin-bottom:8px}
.preview-media img{width:100%;aspect-ratio:1;object-fit:cover;border-radius:8px;cursor:pointer;transition:.2s;border:1px solid var(--border)}
.preview-media img:hover{opacity:.85;transform:scale(1.02)}
.preview-media video{width:100%;max-height:360px;border-radius:8px;background:#000;border:1px solid var(--border)}
.preview-time{font-size:11px;color:var(--text2);margin-top:4px}
.preview-loading{text-align:center;padding:20px;color:var(--text2);font-size:13px}
.preview-error{text-align:center;padding:12px;color:var(--danger);font-size:13px}
.lightbox{position:fixed;inset:0;background:rgba(0,0,0,.92);z-index:999;display:flex;align-items:center;justify-content:center;cursor:zoom-out}
.lightbox img,.lightbox video{max-width:95vw;max-height:95vh;object-fit:contain;border-radius:8px}
@media(max-width:600px){.stats{grid-template-columns:1fr 1fr}.header{padding:10px 14px}.reports{padding:0 12px 40px}.preview-media{grid-template-columns:repeat(auto-fill,minmax(100px,1fr))}}
</style>
</head>
<body>
<div id="login" class="login-wrap">
<div class="login-box">
<h1>🛡️ PaperPhonePlus Admin</h1>
<p id="login-subtitle"></p>
<input class="input" type="password" id="pwd" placeholder="Password" style="margin-bottom:16px"
  onkeydown="if(event.key==='Enter')doLogin()">
<button class="btn btn-primary" onclick="doLogin()" id="login-btn"></button>
<div class="err" id="login-err"></div>
</div>
</div>
<div class="app" id="app">
<div class="header">
<h1>🛡️ PaperPhonePlus Admin</h1>
<select class="lang-sel" id="lang-sel" onchange="setLang(this.value)"></select>
<button class="theme-btn" id="theme-btn" onclick="toggleTheme()" title="Toggle theme"></button>
<button class="logout-btn" onclick="doLogout()" id="logout-btn"></button>
</div>
<div class="stats" id="stats"></div>
<section class="reports" id="directory"></section>
<section class="reports" id="federation"></section>
<div class="filters" id="filters"></div>
<div class="reports" id="reports"></div>
</div>
<script>
const BASE='{{ADMIN_PATH}}';
const I={
en:{server_address:"Server address",federation_servers:"Federated timeline servers",enable:"Enable",disable:"Disable",repair_all:"Repair all friendships",repair_user:"Repair friendships",registered:"Registered",groups:"Groups",members:"Members",previous:"Previous",next:"Next",confirm_repair:"Run friendship repair?",repair_count:"Relationships repaired",operation_failed:"Operation failed",login:'Log In',subtitle:'Content Moderation Dashboard',logout:'Logout',users:'Users',pending:'Pending',total_reports:'Total Reports',blocks:'Blocks',filter_all:'All',filter_pending:'Pending',filter_reviewed:'Reviewed',filter_dismissed:'Dismissed',reporter:'Reporter',target:'Target',reason:'Reason',time:'Time',detail:'Detail',review:'Review',dismiss:'Dismiss',delete_content:'Delete Content',ban_user:'Ban User',confirm_ban:'This will permanently delete the user and all their data. Continue?',confirm_delete:'Delete this content?',no_reports:'No reports found',invalid_pwd:'Invalid password',badge_pending:'Pending',badge_reviewed:'Reviewed',badge_dismissed:'Dismissed',reason_offensive:'Offensive',reason_spam:'Spam',reason_harassment:'Harassment',reason_violence:'Violence',reason_misinformation:'Misinfo',reason_other:'Other',view_content:'View Content',hide_content:'Hide Content',content_deleted:'Content has been deleted',loading:'Loading...'},
zh:{server_address:"服务器地址",federation_servers:"跨服时间线服务器",enable:"启用",disable:"停用",repair_all:"一键修复所有好友关系",repair_user:"修复该用户的好友关系",registered:"注册时间",groups:"群聊",members:"成员数",previous:"上一页",next:"下一页",confirm_repair:"确认修复好友关系？",repair_count:"已修复的好友关系",operation_failed:"操作失败",login:'登录',subtitle:'内容审核管理面板',logout:'退出',users:'用户数',pending:'待处理',total_reports:'总举报',blocks:'拉黑数',filter_all:'全部',filter_pending:'待处理',filter_reviewed:'已审核',filter_dismissed:'已驳回',reporter:'举报人',target:'目标',reason:'原因',time:'时间',detail:'详情',review:'审核通过',dismiss:'驳回',delete_content:'删除内容',ban_user:'封禁用户',confirm_ban:'此操作将永久删除该用户及其所有数据，是否继续？',confirm_delete:'确定删除此内容？',no_reports:'暂无举报',invalid_pwd:'密码错误',badge_pending:'待处理',badge_reviewed:'已审核',badge_dismissed:'已驳回',reason_offensive:'不当内容',reason_spam:'垃圾信息',reason_harassment:'骚扰',reason_violence:'暴力',reason_misinformation:'虚假信息',reason_other:'其他',view_content:'查看内容',hide_content:'收起内容',content_deleted:'该内容已被删除',loading:'加载中...'},
ja:{server_address:"サーバーアドレス",federation_servers:"連合タイムラインのサーバー",enable:"有効化",disable:"無効化",repair_all:"すべてのフレンド関係を修復",repair_user:"このユーザーのフレンド関係を修復",registered:"登録日時",groups:"グループ",members:"メンバー数",previous:"前へ",next:"次へ",confirm_repair:"フレンド関係を修復しますか？",repair_count:"修復した関係",operation_failed:"操作に失敗しました",login:'ログイン',subtitle:'コンテンツモデレーション',logout:'ログアウト',users:'ユーザー',pending:'未処理',total_reports:'報告総数',blocks:'ブロック',filter_all:'すべて',filter_pending:'未処理',filter_reviewed:'確認済',filter_dismissed:'却下',reporter:'報告者',target:'対象',reason:'理由',time:'日時',detail:'詳細',review:'確認',dismiss:'却下',delete_content:'コンテンツ削除',ban_user:'ユーザーBAN',confirm_ban:'ユーザーとすべてのデータを永久に削除しますか？',confirm_delete:'このコンテンツを削除しますか？',no_reports:'報告なし',invalid_pwd:'パスワードが違います',badge_pending:'未処理',badge_reviewed:'確認済',badge_dismissed:'却下',reason_offensive:'不適切',reason_spam:'スパム',reason_harassment:'嫌がらせ',reason_violence:'暴力',reason_misinformation:'誤情報',reason_other:'その他',view_content:'コンテンツ表示',hide_content:'閉じる',content_deleted:'コンテンツは削除されました',loading:'読み込み中...'},
ko:{server_address:"서버 주소",federation_servers:"연합 타임라인 서버",enable:"활성화",disable:"비활성화",repair_all:"모든 친구 관계 복구",repair_user:"이 사용자의 친구 관계 복구",registered:"가입 일시",groups:"그룹",members:"멤버 수",previous:"이전",next:"다음",confirm_repair:"친구 관계를 복구할까요?",repair_count:"복구한 친구 관계",operation_failed:"작업 실패",login:'로그인',subtitle:'콘텐츠 관리 대시보드',logout:'로그아웃',users:'사용자',pending:'대기중',total_reports:'총 신고',blocks:'차단',filter_all:'전체',filter_pending:'대기중',filter_reviewed:'검토됨',filter_dismissed:'기각',reporter:'신고자',target:'대상',reason:'사유',time:'시간',detail:'상세',review:'검토',dismiss:'기각',delete_content:'콘텐츠 삭제',ban_user:'사용자 차단',confirm_ban:'사용자와 모든 데이터를 영구 삭제하시겠습니까?',confirm_delete:'이 콘텐츠를 삭제하시겠습니까?',no_reports:'신고 없음',invalid_pwd:'비밀번호 오류',badge_pending:'대기중',badge_reviewed:'검토됨',badge_dismissed:'기각',reason_offensive:'부적절',reason_spam:'스팸',reason_harassment:'괴롭힘',reason_violence:'폭력',reason_misinformation:'허위정보',reason_other:'기타',view_content:'콘텐츠 보기',hide_content:'닫기',content_deleted:'콘텐츠가 삭제되었습니다',loading:'로딩...'},
fr:{server_address:"Adresse du serveur",federation_servers:"Serveurs de fils fédérés",enable:"Activer",disable:"Désactiver",repair_all:"Réparer toutes les relations",repair_user:"Réparer les relations de ce compte",registered:"Inscription",groups:"Groupes",members:"Membres",previous:"Précédent",next:"Suivant",confirm_repair:"Réparer les relations entre amis ?",repair_count:"Relations réparées",operation_failed:"Échec de l’opération",login:'Connexion',subtitle:'Modération de contenu',logout:'Déconnexion',users:'Utilisateurs',pending:'En attente',total_reports:'Signalements',blocks:'Blocages',filter_all:'Tous',filter_pending:'En attente',filter_reviewed:'Examiné',filter_dismissed:'Rejeté',reporter:'Signaleur',target:'Cible',reason:'Raison',time:'Date',detail:'Détail',review:'Examiner',dismiss:'Rejeter',delete_content:'Supprimer',ban_user:'Bannir',confirm_ban:'Supprimer définitivement cet utilisateur et toutes ses données ?',confirm_delete:'Supprimer ce contenu ?',no_reports:'Aucun signalement',invalid_pwd:'Mot de passe incorrect',badge_pending:'En attente',badge_reviewed:'Examiné',badge_dismissed:'Rejeté',reason_offensive:'Offensant',reason_spam:'Spam',reason_harassment:'Harcèlement',reason_violence:'Violence',reason_misinformation:'Désinformation',reason_other:'Autre',view_content:'Voir le contenu',hide_content:'Masquer',content_deleted:'Le contenu a été supprimé',loading:'Chargement...'},
de:{server_address:"Serveradresse",federation_servers:"Server für föderierte Chroniken",enable:"Aktivieren",disable:"Deaktivieren",repair_all:"Alle Freundschaften reparieren",repair_user:"Freundschaften dieses Kontos reparieren",registered:"Registriert",groups:"Gruppen",members:"Mitglieder",previous:"Zurück",next:"Weiter",confirm_repair:"Freundschaften reparieren?",repair_count:"Reparierte Freundschaften",operation_failed:"Vorgang fehlgeschlagen",login:'Anmelden',subtitle:'Inhaltsmoderation',logout:'Abmelden',users:'Benutzer',pending:'Ausstehend',total_reports:'Meldungen',blocks:'Blockiert',filter_all:'Alle',filter_pending:'Ausstehend',filter_reviewed:'Geprüft',filter_dismissed:'Abgelehnt',reporter:'Melder',target:'Ziel',reason:'Grund',time:'Zeit',detail:'Detail',review:'Prüfen',dismiss:'Ablehnen',delete_content:'Löschen',ban_user:'Sperren',confirm_ban:'Benutzer und alle Daten dauerhaft löschen?',confirm_delete:'Diesen Inhalt löschen?',no_reports:'Keine Meldungen',invalid_pwd:'Falsches Passwort',badge_pending:'Ausstehend',badge_reviewed:'Geprüft',badge_dismissed:'Abgelehnt',reason_offensive:'Anstößig',reason_spam:'Spam',reason_harassment:'Belästigung',reason_violence:'Gewalt',reason_misinformation:'Falschinfo',reason_other:'Sonstiges',view_content:'Inhalt anzeigen',hide_content:'Ausblenden',content_deleted:'Inhalt wurde gelöscht',loading:'Laden...'},
es:{server_address:"Dirección del servidor",federation_servers:"Servidores de cronologías federadas",enable:"Activar",disable:"Desactivar",repair_all:"Reparar todas las amistades",repair_user:"Reparar las amistades de esta cuenta",registered:"Registro",groups:"Grupos",members:"Miembros",previous:"Anterior",next:"Siguiente",confirm_repair:"¿Reparar las amistades?",repair_count:"Amistades reparadas",operation_failed:"La operación falló",login:'Iniciar sesión',subtitle:'Panel de moderación',logout:'Cerrar sesión',users:'Usuarios',pending:'Pendiente',total_reports:'Reportes',blocks:'Bloqueos',filter_all:'Todos',filter_pending:'Pendiente',filter_reviewed:'Revisado',filter_dismissed:'Descartado',reporter:'Reportador',target:'Objetivo',reason:'Razón',time:'Fecha',detail:'Detalle',review:'Revisar',dismiss:'Descartar',delete_content:'Eliminar',ban_user:'Banear',confirm_ban:'¿Eliminar permanentemente este usuario y todos sus datos?',confirm_delete:'¿Eliminar este contenido?',no_reports:'Sin reportes',invalid_pwd:'Contraseña incorrecta',badge_pending:'Pendiente',badge_reviewed:'Revisado',badge_dismissed:'Descartado',reason_offensive:'Ofensivo',reason_spam:'Spam',reason_harassment:'Acoso',reason_violence:'Violencia',reason_misinformation:'Desinformación',reason_other:'Otro',view_content:'Ver contenido',hide_content:'Ocultar',content_deleted:'El contenido ha sido eliminado',loading:'Cargando...'},
ru:{server_address:"Адрес сервера",federation_servers:"Серверы федеративных лент",enable:"Включить",disable:"Отключить",repair_all:"Восстановить все связи друзей",repair_user:"Восстановить связи этого пользователя",registered:"Дата регистрации",groups:"Группы",members:"Участники",previous:"Назад",next:"Далее",confirm_repair:"Восстановить связи друзей?",repair_count:"Восстановлено связей",operation_failed:"Ошибка операции",login:'Войти',subtitle:'Панель модерации',logout:'Выход',users:'Пользователи',pending:'Ожидает',total_reports:'Жалобы',blocks:'Блокировки',filter_all:'Все',filter_pending:'Ожидает',filter_reviewed:'Рассмотрено',filter_dismissed:'Отклонено',reporter:'Отправитель',target:'Цель',reason:'Причина',time:'Дата',detail:'Подробности',review:'Рассмотреть',dismiss:'Отклонить',delete_content:'Удалить',ban_user:'Забанить',confirm_ban:'Удалить пользователя и все данные навсегда?',confirm_delete:'Удалить контент?',no_reports:'Нет жалоб',invalid_pwd:'Неверный пароль',badge_pending:'Ожидает',badge_reviewed:'Рассмотрено',badge_dismissed:'Отклонено',reason_offensive:'Оскорбление',reason_spam:'Спам',reason_harassment:'Травля',reason_violence:'Насилие',reason_misinformation:'Дезинфо',reason_other:'Другое',view_content:'Просмотр',hide_content:'Скрыть',content_deleted:'Контент был удалён',loading:'Загрузка...'}
};
let L='en',token=localStorage.getItem('admin_token');
function t(k){return(I[L]||I.en)[k]||k}
function setLang(l){L=l;localStorage.setItem('admin_lang',l);renderAll()}
function $(id){return document.getElementById(id)}
async function api(path,opt={}){
  const h={'Content-Type':'application/json'};
  if(token)h['Authorization']='Bearer '+token;
  const r=await fetch(BASE+'/api'+path,{...opt,headers:{...h,...(opt.headers||{})}});
  if(!r.ok)throw await r.json().catch(()=>({error:'Error'}));
  return r.json();
}
async function doLogin(){
  const pw=$('pwd').value;if(!pw)return;
  try{const r=await api('/login',{method:'POST',body:JSON.stringify({password:pw})});
    token=r.token;localStorage.setItem('admin_token',token);showApp();
  }catch(e){$('login-err').textContent=t('invalid_pwd')}
}
function doLogout(){token=null;localStorage.removeItem('admin_token');showLogin()}
function showLogin(){$('login').style.display='flex';$('app').style.display='none';renderLogin()}
function showApp(){$('login').style.display='none';$('app').style.display='block';renderAll();loadData();loadDirectory(0);loadFederation()}
function renderLogin(){
  $('login-subtitle').textContent=t('subtitle');
  $('login-btn').textContent=t('login');
  $('pwd').placeholder='Password';$('login-err').textContent='';
}
let stats={},reports=[],curFilter='pending';
async function loadData(){
  try{stats=await api('/stats')}catch(e){doLogout();return}
  try{reports=await api('/reports?status='+(curFilter==='all'?'all':curFilter))}catch(e){reports=[]}
  renderAll();
}
function renderAll(){
  renderDirectory();
  renderFederation();
  renderLogin();
  // Lang selector
  const ls=$('lang-sel');ls.innerHTML='';
  for(const k of Object.keys(I)){const o=document.createElement('option');o.value=k;o.textContent=k.toUpperCase();if(k===L)o.selected=true;ls.appendChild(o)}
  $('logout-btn').textContent=t('logout');
  // Stats
  $('stats').innerHTML=`
    <div class="stat-card"><div class="num">${stats.users||0}</div><div class="label">${t('users')}</div></div>
    <div class="stat-card"><div class="num">${stats.reports_pending||0}</div><div class="label">${t('pending')}</div></div>
    <div class="stat-card"><div class="num">${stats.reports_total||0}</div><div class="label">${t('total_reports')}</div></div>
    <div class="stat-card"><div class="num">${stats.blocks||0}</div><div class="label">${t('blocks')}</div></div>`;
  // Filters
  const fk=[['pending','filter_pending'],['all','filter_all'],['reviewed','filter_reviewed'],['dismissed','filter_dismissed']];
  $('filters').innerHTML=fk.map(([v,k])=>`<button class="filter-btn${curFilter===v?' active':''}" onclick="setFilter('${v}')">${t(k)}</button>`).join('');
  // Reports
  if(!reports.length){$('reports').innerHTML=`<div class="empty">${t('no_reports')}</div>`;return}
  $('reports').innerHTML=reports.map(r=>{
    const badge=r.status==='pending'?'badge-pending':r.status==='reviewed'?'badge-reviewed':'badge-dismissed';
    const reasonKey='reason_'+(r.reason||'other');
    const d=new Date(r.created_at);const ts=d.toLocaleString();
    const canAct=r.status==='pending';
    const canDel=r.target_type==='moment'||r.target_type==='timeline_post';
    const canPreview=r.target_type==='moment'||r.target_type==='timeline_post'||r.target_type==='user';
    return `<div class="report-card">
      <div class="report-head">
        <div><span class="badge badge-type">${r.target_type}</span> <span class="badge ${badge}">${t('badge_'+r.status)}</span>
        <div class="report-meta"><span>${t('reporter')}: ${r.reporter_id.slice(0,8)}…</span><span>${t('target')}: ${r.target_id}</span><span>${t('reason')}: ${t(reasonKey)}</span><span>${t('time')}: ${ts}</span></div></div>
      </div>
      ${r.detail?`<div class="report-detail">${esc(r.detail)}</div>`:''}
      <div class="report-actions">
        ${canPreview?`<button class="preview-toggle" id="pbtn-${r.id}" onclick="togglePreview('${r.target_type}','${r.target_id}',${r.id})">${t('view_content')}</button>`:''}
        ${canAct?`<button class="btn btn-sm btn-success" onclick="actReview(${r.id})">${t('review')}</button>
        <button class="btn btn-sm btn-warn" onclick="actDismiss(${r.id})">${t('dismiss')}</button>`:''}
        ${canDel?`<button class="btn btn-sm btn-danger" onclick="actDelete('${r.target_type}','${r.target_id}')">${t('delete_content')}</button>`:''}
        ${r.target_type==='user'?`<button class="btn btn-sm btn-danger" onclick="actBan('${r.target_id}')">${t('ban_user')}</button>`:''}
      </div>
      <div class="content-preview" id="preview-${r.id}"></div>
    </div>`}).join('');
}
let directory, directoryOffset=0;
async function loadDirectory(offset){
  try{
    directory=await api('/directory?offset='+offset);
    directoryOffset=offset;
    renderDirectory();
  }catch{alert(t('operation_failed'))}
}
function renderDirectory(){
  if(!directory)return;
  $('directory').innerHTML=`
    <h2>${t('users')}</h2>
    <button type="button" class="btn" data-repair="all">${t('repair_all')}</button>
    <ul>${directory.users.map((user,index)=>`<li>${esc(user.username)} · ${t('registered')} ${new Date(user.created_at).toLocaleString(L)}
      <button type="button" class="btn" data-repair="${index}">${t('repair_user')}</button></li>`).join('')}</ul>
    <h2>${t('groups')} (${directory.group_count})</h2>
    <ul>${directory.groups.map(group=>`<li>${esc(group.name)} · ${t('members')} ${group.member_count}</li>`).join('')}</ul>
    <button type="button" class="btn" data-offset="${directoryOffset-50}" ${directoryOffset===0?'disabled':''}>${t('previous')}</button>
    <button type="button" class="btn" data-offset="${directoryOffset+50}" ${directory.has_next?'':'disabled'}>${t('next')}</button>`;
}
$('directory').addEventListener('click',async event=>{
  const button=event.target.closest('button');
  if(!button||button.disabled)return;
  if(button.dataset.offset!==undefined){
    await loadDirectory(Number(button.dataset.offset));
    return;
  }
  if(!confirm(t('confirm_repair')))return;
  const user=directory.users[Number(button.dataset.repair)];
  button.disabled=true;
  try{
    const result=await api('/friends/repair',{method:'POST',body:JSON.stringify(user?{user_id:user.id}:{})});
    alert(t('repair_count')+' '+result.repaired);
  }catch{alert(t('operation_failed'))}
  finally{button.disabled=false}
});
let federationServers;
async function loadFederation(){
  try{
    federationServers=await api('/federation/servers');
    renderFederation();
  }catch{alert(t('operation_failed'))}
}
function renderFederation(){
  if(!federationServers)return;
  $('federation').innerHTML=`
    <h2>${t('federation_servers')}</h2>
    <form id="federation-form">
      <label>${t('server_address')} <input name="domain" required maxlength="253" placeholder="example.com"></label>
      <button class="btn">${t('enable')}</button>
    </form>
    <ul>${Object.entries(federationServers).map(([domain,enabled],index)=>`
      <li>${esc(domain)} <button type="button" class="btn" data-server="${index}">${t(enabled?'disable':'enable')}</button></li>`
    ).join('')}</ul>`;
}
async function setFederationServer(domain,enabled){
  try{
    await api('/federation/servers',{method:'POST',body:JSON.stringify({domain,enabled})});
    await loadFederation();
  }catch{alert(t('operation_failed'))}
}
$('federation').addEventListener('submit',event=>{
  event.preventDefault();
  if(event.target.id==='federation-form')setFederationServer(new FormData(event.target).get('domain'),true);
});
$('federation').addEventListener('click',event=>{
  const button=event.target.closest('[data-server]');
  if(!button)return;
  const [domain,enabled]=Object.entries(federationServers)[Number(button.dataset.server)];
  setFederationServer(domain,!enabled);
});
function esc(s){const d=document.createElement('div');d.textContent=s;return d.innerHTML}
function setFilter(f){curFilter=f;loadData()}
async function actReview(id){try{await api(`/reports/${id}/review`,{method:'POST'});loadData()}catch(e){alert(e.error||'Error')}}
async function actDismiss(id){try{await api(`/reports/${id}/dismiss`,{method:'POST'});loadData()}catch(e){alert(e.error||'Error')}}
async function actDelete(type,id){if(!confirm(t('confirm_delete')))return;try{await api(`/content/${type}/${id}`,{method:'DELETE'});loadData()}catch(e){alert(e.error||'Error')}}
async function actBan(id){if(!confirm(t('confirm_ban')))return;try{await api(`/users/${id}/ban`,{method:'POST'});loadData()}catch(e){alert(e.error||'Error')}}
// Content preview
const previewCache={};
async function togglePreview(type,targetId,reportId){
  const box=$('preview-'+reportId);
  const btn=$('pbtn-'+reportId);
  if(box.classList.contains('open')){box.classList.remove('open');btn.textContent=t('view_content');return}
  box.classList.add('open');
  btn.textContent=t('hide_content');
  const cacheKey=type+':'+targetId;
  if(previewCache[cacheKey]){renderPreview(box,previewCache[cacheKey]);return}
  box.innerHTML=`<div class="preview-loading">${t('loading')}</div>`;
  try{
    const data=await api(`/content/${type}/${targetId}/preview`);
    previewCache[cacheKey]=data;
    renderPreview(box,data);
  }catch(e){
    box.innerHTML=`<div class="preview-error">${t('content_deleted')}</div>`;
  }
}
function renderPreview(box,data){
  let html='';
  // Author
  if(data.user){
    const av=data.user.avatar?`<img class="preview-avatar" src="${esc(data.user.avatar)}" onerror="this.style.display='none';this.nextElementSibling.style.display='flex'">`:'';const ph=`<div class="preview-avatar-placeholder" ${data.user.avatar?'style="display:none"':''}>👤</div>`;
    html+=`<div class="preview-author">${av}${ph}<div class="preview-author-info"><div class="preview-author-name">${esc(data.user.nickname||'')}${data.user.username?' (@'+esc(data.user.username)+')':''}</div><div class="preview-author-id">ID: ${esc(data.user_id||data.id||'')}</div></div></div>`;
  }
  // Text
  if(data.text_content)html+=`<div class="preview-text">${esc(data.text_content)}</div>`;
  // Images (moments)
  if(data.images&&data.images.length){
    html+='<div class="preview-media">';
    data.images.forEach(u=>{html+=`<img src="${esc(u)}" onclick="openLightbox('${esc(u)}','image')" onerror="this.style.display='none'">`;});
    html+='</div>';
  }
  // Videos (moments)
  if(data.videos&&data.videos.length){
    html+='<div class="preview-media">';
    data.videos.forEach(v=>{html+=`<video src="${esc(v.url)}" controls preload="metadata" ${v.thumbnail?'poster="'+esc(v.thumbnail)+'"':''}></video>`;});
    html+='</div>';
  }
  // Media (timeline)
  if(data.media&&data.media.length){
    html+='<div class="preview-media">';
    data.media.forEach(m=>{
      if(m.media_type==='video')html+=`<video src="${esc(m.url)}" controls preload="metadata" ${m.thumbnail?'poster="'+esc(m.thumbnail)+'"':''}></video>`;
      else html+=`<img src="${esc(m.url)}" onclick="openLightbox('${esc(m.url)}','image')" onerror="this.style.display='none'">`;
    });
    html+='</div>';
  }
  // Time
  if(data.created_at)html+=`<div class="preview-time">${t('time')}: ${new Date(data.created_at).toLocaleString()}</div>`;
  box.innerHTML=html;
}
function openLightbox(url,type){
  const lb=document.createElement('div');lb.className='lightbox';lb.onclick=()=>lb.remove();
  if(type==='video'){lb.innerHTML=`<video src="${url}" controls autoplay style="max-width:95vw;max-height:95vh">`}
  else{lb.innerHTML=`<img src="${url}">`}
  document.body.appendChild(lb);
}
// Theme
let curTheme=localStorage.getItem('admin_theme')||(window.matchMedia('(prefers-color-scheme:light)').matches?'light':'dark');
function applyTheme(th){curTheme=th;document.documentElement.setAttribute('data-theme',th);localStorage.setItem('admin_theme',th);const btn=$('theme-btn');if(btn)btn.textContent=th==='dark'?'☀️':'🌙'}
function toggleTheme(){applyTheme(curTheme==='dark'?'light':'dark')}
applyTheme(curTheme);
// Init
L=localStorage.getItem('admin_lang')||'en';
if(token){showApp()}else{showLogin()}
</script>
</body>
</html>"##;
