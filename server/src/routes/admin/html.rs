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
/* Administration shell */
html[data-theme="light"]{
  color-scheme:light;
  --bg:#f3f5f8;--bg2:#fff;--bg3:#e9eef5;--card:#fff;--border:#dce3ed;
  --text:#152339;--text2:#576982;--accent:#284fba;--accent2:#3158c1;
  --danger:#a4293f;--success:#187257;--warn:#8d5715;
  --nav:#13233d;--nav-active:#263d62;--nav-text:#dce6f7;--nav-muted:#9aaccc;
}
html[data-theme="dark"]{
  color-scheme:dark;
  --bg:#101827;--bg2:#192437;--bg3:#24314a;--card:#192437;--border:#304059;
  --text:#edf3ff;--text2:#aabbd4;--accent:#425fcb;--accent2:#a5b9ff;
  --danger:#f19aa6;--success:#83dbb3;--warn:#ffcf8f;
  --nav:#101b30;--nav-active:#263d62;--nav-text:#e1ebff;--nav-muted:#a5b5d4;
}
body{font-family:Inter,-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;font-size:14px}
[hidden]{display:none!important}
:focus-visible{outline:2px solid var(--accent2);outline-offset:3px}
.app{grid-template-columns:248px minmax(0,1fr);min-height:100vh}
.sidebar{background:var(--nav);color:var(--nav-text);height:100vh;position:sticky;top:0;padding:28px 18px}
.brand{display:flex;align-items:center;gap:12px;padding:0 5px 28px;font-size:15px;font-weight:720;letter-spacing:-.02em}
.brand small{display:block;margin-top:3px;color:var(--nav-muted);font-size:11px;font-weight:500;letter-spacing:.015em}
.brand-mark{display:grid;place-items:center;flex:0 0 40px;height:40px;border-radius:12px;background:#dce7ff;color:#1d3b8e;font-size:21px;font-weight:800}
#navigation{display:grid;gap:5px;border-top:1px solid #ffffff20;padding-top:19px}
#navigation a{display:flex;align-items:center;gap:11px;min-height:43px;padding:8px 12px;color:var(--nav-text);text-decoration:none;border:1px solid transparent;border-radius:9px;line-height:1.25}
#navigation a:hover,#navigation a[aria-current]{background:var(--nav-active)}
#navigation a[aria-current]{color:#fff;border-color:#ffffff26;font-weight:700}
.nav-icon{width:22px;flex:0 0 22px;text-align:center;color:#adbfed;font-size:17px}
.workspace{min-width:0}
.toolbar{display:flex;align-items:center;gap:9px;padding:12px clamp(16px,4vw,48px);min-height:64px;background:var(--card);border-bottom:1px solid var(--border)}
.breadcrumb{flex:1;color:var(--text2);font-size:13px}
.toolbar select,.toolbar button{min-height:36px;border-radius:8px}
.theme-btn,.logout-btn,.lang-sel{color:var(--text);background:var(--card)}
.workspace-body{max-width:1440px;margin:0 auto;padding:clamp(24px,4vw,48px)}
#page-title{font-size:clamp(25px,3.2vw,40px);font-weight:760;letter-spacing:-.045em;line-height:1.15;margin-bottom:26px;overflow-wrap:anywhere}
#page-title:focus{outline:none}
.stats{grid-template-columns:repeat(4,minmax(0,1fr));gap:14px;padding:0;margin:0;max-width:none}
.stat-card{display:block;text-align:left;text-decoration:none;color:var(--text);padding:20px;min-width:0;border-radius:13px;box-shadow:0 2px 3px #142b4808}
a.stat-card:hover,.shortcuts a:hover{border-color:var(--accent2)}
.stat-card .num{font-size:clamp(26px,3vw,38px);font-variant-numeric:tabular-nums;margin-top:9px;background:none;-webkit-text-fill-color:currentColor;color:var(--text);letter-spacing:-.04em}
.stat-card .label{font-size:13px;margin:0;font-weight:600;overflow-wrap:anywhere}
.shortcuts{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px;margin-top:24px}
.shortcuts a{min-height:62px;display:flex;align-items:center;gap:12px;padding:14px 17px;background:var(--card);border:1px solid var(--border);border-radius:11px;text-decoration:none;color:var(--text)}
.shortcuts .nav-icon{color:var(--accent2);background:var(--bg3);border-radius:8px;min-width:34px;line-height:34px}
.shortcut-arrow{margin-left:auto;color:var(--text2)}
.panel,.reports>.empty{background:var(--card);border:1px solid var(--border);border-radius:13px}
.panel{overflow:hidden}
.maintenance{padding:15px 17px}
.maintenance-actions{display:flex;flex-wrap:wrap;gap:10px}
.maintenance p:empty{display:none}
.panel-bar,.pager{display:flex;align-items:center;gap:10px;padding:15px 17px}
.pager{justify-content:flex-end;border-top:1px solid var(--border)}
.source-form{align-items:end;flex-wrap:wrap}
.source-form label{display:grid;gap:6px;font-weight:600;flex:1;min-width:min(100%,220px)}
.source-form .input{max-width:550px;padding:8px 11px;min-height:38px}
.table-scroll{overflow-x:auto}
table{width:100%;border-collapse:collapse;text-align:left}
th,td{padding:13px 17px;overflow-wrap:anywhere}
th{font-size:12px;color:var(--text2);font-weight:700;background:var(--bg)}
td{border-top:1px solid var(--border)}
td:has(button){text-align:right}
tbody tr:hover{background:var(--bg)}
.btn:not(.btn-primary):not(.btn-danger):not(.btn-success):not(.btn-warn){border:1px solid var(--border);background:var(--card);color:var(--text)}
.btn-sm{min-height:34px}
.btn-primary{background:var(--accent)}
.btn-danger{background:#94293e}
.btn-success{background:#16684d}
.btn-warn{background:var(--bg3);color:var(--text);border:1px solid var(--border)}
.filters,.reports{max-width:none;padding:0;margin:0}
.filters{margin-bottom:16px}
.filter-btn{border-radius:8px}
.report-card{padding:18px;border-radius:12px;margin-top:0;margin-bottom:12px}
.report-card:hover{border-color:var(--border);transform:none}
.report-meta{overflow-wrap:anywhere}
.login-wrap{background:radial-gradient(ellipse at top,var(--bg3),var(--bg) 65%)}
.login-box{box-shadow:0 16px 48px #0c1d4316;text-align:left}
.login-box h1{background:none;color:var(--text);-webkit-text-fill-color:currentColor;letter-spacing:-.035em}
@media(max-width:950px){.app{grid-template-columns:210px minmax(0,1fr)}.stats{grid-template-columns:repeat(2,minmax(0,1fr))}}
@media(max-width:680px){
  .app{grid-template-columns:minmax(0,1fr)}
  .sidebar{position:static;height:auto;padding:13px 13px 10px}
  .brand{padding:0 4px 12px}.brand-mark{flex-basis:32px;height:32px;border-radius:8px;font-size:17px}
  #navigation{display:flex;overflow-x:auto;gap:4px;padding-top:9px}
  #navigation a{white-space:nowrap;min-height:38px;padding:6px 9px;gap:4px}
  .toolbar{padding:8px 12px;min-height:52px}.breadcrumb{display:none}.toolbar select{margin-right:auto}
  .workspace-body{padding:22px 13px}.shortcuts{grid-template-columns:1fr;margin-top:14px}
  .stat-card{padding:13px}.stat-card .label{font-size:12px}
  td,th{padding:10px}.report-card{padding:13px}
}
</style>
</head>
<body>
<div id="login" class="login-wrap">
<div class="login-box">
<h1>PaperPhonePlus</h1>
<p id="login-subtitle"></p>
<input class="input" type="password" id="pwd" placeholder="Password" style="margin-bottom:16px"
  onkeydown="if(event.key==='Enter')doLogin()">
<button class="btn btn-primary" onclick="doLogin()" id="login-btn"></button>
<div class="err" id="login-err"></div>
</div>
</div>
<div class="app" id="app">
<aside class="sidebar">
  <div class="brand"><span class="brand-mark">P</span><span>PaperPhonePlus<small id="brand-caption"></small></span></div>
  <nav id="navigation" aria-label="PaperPhonePlus"></nav>
</aside>
<main class="workspace">
  <div class="toolbar">
    <div id="breadcrumb" class="breadcrumb"></div>
    <select class="lang-sel" id="lang-sel" onchange="setLang(this.value)"></select>
    <button class="theme-btn" id="theme-btn" onclick="toggleTheme()"></button>
    <button class="logout-btn" onclick="doLogout()" id="logout-btn"></button>
  </div>
  <div class="workspace-body">
    <h1 id="page-title" tabindex="-1"></h1>
    <section data-page="overview" id="overview">
      <div class="stats" id="stats"></div>
      <div class="shortcuts" id="shortcuts"></div>
    </section>
    <section data-page="moderation" hidden>
      <div class="filters" id="filters"></div>
      <div class="reports" id="reports"></div>
    </section>
    <section data-page="users" id="directory" hidden></section>
    <section data-page="groups" id="group-directory" hidden></section>
    <section data-page="timeline" hidden>
      <div class="panel">
        <div class="maintenance">
          <p id="timeline-scope"></p>
          <p id="timeline-publishing" hidden></p>
          <div class="maintenance-actions">
            <button type="button" class="btn" id="repair-covers"></button>
            <button type="button" class="btn" id="allow-all"></button>
            <button type="button" class="btn" id="deny-all"></button>
          </div>
          <p id="cover-progress" role="status"></p>
          <p id="visibility-result" role="status"></p>
        </div>
      </div>
    </section>
    <section data-page="federation" id="federation" hidden></section>
  </div>
</main>
</div>
<script>
const BASE='{{ADMIN_PATH}}';
const I={
en:{reset_keys:"Reset identity keys",reset_pending:"Awaiting login",reset_warning:"All devices will be signed out. Old messages may become unreadable. Verify contacts again. Type the exact username to confirm.",timeline_maintenance:"Timeline maintenance",timeline_scope:"Repair uses videos stored on this server. It fills missing covers and replaces black covers with usable frames from the video. A confirmed black cover is removed if no usable frame is found.",repair_covers:"Repair video covers",allow_all:"Allow all posts on federated timelines",deny_all:"Disallow all posts on federated timelines",confirm_allow:"Allow all existing timeline posts to appear on federated timelines? This includes posts previously visible only on this server.",confirm_deny:"Disallow all existing posts from appearing on federated timelines? They will still be visible on this server.",publish_off:"Federated timeline publishing is disabled on this server. Allowed posts can be shared once server-wide publishing is enabled.",repair_running:"Repairing video covers…",repair_done:"Cover repair finished.",repair_stopped:"Cover repair stopped. You can retry it.",cover_repaired:"Repaired",cover_skipped:"Skipped",cover_unresolved:"Extraction failed",visibility_changed:"Posts updated",last_online:"Last online",enabled:"Enabled",disabled:"Disabled",administration:"Administration",overview:"Overview",moderation:"Reports",local_users:"Local users",groups_page:"Groups",federation_page:"Federated servers",status:"Status",empty:"No records",password:"Password",language:"Language",theme:"Toggle theme",name:"Name",account:"Account",server_address:"Server address",federation_servers:"Federated timeline servers",enable:"Enable",disable:"Disable",repair_all:"Repair all friendships",repair_user:"Repair friendships",registered:"Registered",groups:"Groups",members:"Members",previous:"Previous",next:"Next",confirm_repair:"Run friendship repair?",repair_count:"Relationships repaired",operation_failed:"Operation failed",login:'Log In',subtitle:'Content Moderation Dashboard',logout:'Logout',users:'Users',pending:'Pending',total_reports:'Total Reports',blocks:'Blocks',filter_all:'All',filter_pending:'Pending',filter_reviewed:'Reviewed',filter_dismissed:'Dismissed',reporter:'Reporter',target:'Target',reason:'Reason',time:'Time',detail:'Detail',review:'Review',dismiss:'Dismiss',delete_content:'Delete Content',ban_user:'Ban User',confirm_ban:'This will permanently delete the user and all their data. Continue?',confirm_delete:'Delete this content?',no_reports:'No reports found',invalid_pwd:'Invalid password',badge_pending:'Pending',badge_reviewed:'Reviewed',badge_dismissed:'Dismissed',reason_offensive:'Offensive',reason_spam:'Spam',reason_harassment:'Harassment',reason_violence:'Violence',reason_misinformation:'Misinfo',reason_other:'Other',view_content:'View Content',hide_content:'Hide Content',content_deleted:'Content has been deleted',loading:'Loading...'},
zh:{reset_keys:"重置身份密钥",reset_pending:"等待重新登录",reset_warning:"将退出该账号的所有设备。旧消息可能无法解密，需重新验证好友。请输入完整用户名确认。",timeline_maintenance:"时间线维护",timeline_scope:"封面修复读取本服存储的视频，补齐缺失封面，并从视频中抽取可用画面替换黑屏封面。 找不到可用画面时，会移除已确认的黑屏封面。",repair_covers:"一键修复视频封面",allow_all:"允许所有贴文公开到跨服时间线",deny_all:"禁止所有贴文公开到跨服时间线",confirm_allow:"确定允许本服现有的所有时间线贴文公开到跨服时间线？此前仅在本服显示的贴文也会被公开。",confirm_deny:"确定禁止本服现有的所有时间线贴文公开到跨服时间线？本服时间线仍可查看这些贴文。",publish_off:"服务器的跨服时间线发布已关闭。开启服务器发布后，允许公开的贴文才会对外提供。",repair_running:"正在修复视频封面…",repair_done:"封面修复已完成。",repair_stopped:"封面修复已中止，可以重试。",cover_repaired:"已修复",cover_skipped:"已跳过",cover_unresolved:"提取失败",visibility_changed:"已更新贴文数",last_online:"最后上线时间",enabled:"已启用",disabled:"已停用",administration:"管理后台",overview:"概览",moderation:"举报审核",local_users:"本服用户",groups_page:"群聊",federation_page:"跨服服务器",status:"状态",empty:"暂无记录",password:"密码",language:"语言",theme:"切换主题",name:"名称",account:"账号",server_address:"服务器地址",federation_servers:"跨服时间线服务器",enable:"启用",disable:"停用",repair_all:"一键修复所有好友关系",repair_user:"修复该用户的好友关系",registered:"注册时间",groups:"群聊",members:"成员数",previous:"上一页",next:"下一页",confirm_repair:"确认修复好友关系？",repair_count:"已修复的好友关系",operation_failed:"操作失败",login:'登录',subtitle:'内容审核管理面板',logout:'退出',users:'用户数',pending:'待处理',total_reports:'总举报',blocks:'拉黑数',filter_all:'全部',filter_pending:'待处理',filter_reviewed:'已审核',filter_dismissed:'已驳回',reporter:'举报人',target:'目标',reason:'原因',time:'时间',detail:'详情',review:'审核通过',dismiss:'驳回',delete_content:'删除内容',ban_user:'封禁用户',confirm_ban:'此操作将永久删除该用户及其所有数据，是否继续？',confirm_delete:'确定删除此内容？',no_reports:'暂无举报',invalid_pwd:'密码错误',badge_pending:'待处理',badge_reviewed:'已审核',badge_dismissed:'已驳回',reason_offensive:'不当内容',reason_spam:'垃圾信息',reason_harassment:'骚扰',reason_violence:'暴力',reason_misinformation:'虚假信息',reason_other:'其他',view_content:'查看内容',hide_content:'收起内容',content_deleted:'该内容已被删除',loading:'加载中...'},
ja:{reset_keys:"本人確認鍵をリセット",reset_pending:"再ログイン待ち",reset_warning:"全端末からログアウトします。過去のメッセージが読めなくなる場合があります。友だちを再確認してください。ユーザー名を正確に入力してください。",timeline_maintenance:"タイムラインのメンテナンス",timeline_scope:"このサーバーに保存された動画を使い、欠けているカバーを補い、黒いカバーを映像のあるフレームに置き換えます。 使えるフレームがなければ、黒いカバーを削除します。",repair_covers:"動画カバーを一括修復",allow_all:"すべての投稿の連合タイムラインへの公開を許可",deny_all:"すべての投稿の連合タイムラインへの公開を禁止",confirm_allow:"既存のすべての投稿を連合タイムラインに公開しますか？ このサーバー内だけで表示されていた投稿も含まれます。",confirm_deny:"既存のすべての投稿の連合タイムラインへの公開を禁止しますか？ このサーバー内では引き続き表示されます。",publish_off:"このサーバーでは連合タイムラインへの公開が無効です。サーバー全体の公開を有効にすると、許可済みの投稿を公開できます。",repair_running:"動画カバーを修復しています…",repair_done:"カバーの補完が完了しました。",repair_stopped:"カバーの補完が中断しました。再試行できます。",cover_repaired:"補完済み",cover_skipped:"スキップ",cover_unresolved:"抽出失敗",visibility_changed:"更新した投稿数",last_online:"最終オンライン日時",enabled:"有効",disabled:"無効",administration:"管理画面",overview:"概要",moderation:"通報",local_users:"ローカルユーザー",groups_page:"グループ",federation_page:"連合サーバー",status:"状態",empty:"データがありません",password:"パスワード",language:"言語",theme:"テーマを切り替える",name:"名前",account:"アカウント",server_address:"サーバーアドレス",federation_servers:"連合タイムラインのサーバー",enable:"有効化",disable:"無効化",repair_all:"すべてのフレンド関係を修復",repair_user:"このユーザーのフレンド関係を修復",registered:"登録日時",groups:"グループ",members:"メンバー数",previous:"前へ",next:"次へ",confirm_repair:"フレンド関係を修復しますか？",repair_count:"修復した関係",operation_failed:"操作に失敗しました",login:'ログイン',subtitle:'コンテンツモデレーション',logout:'ログアウト',users:'ユーザー',pending:'未処理',total_reports:'報告総数',blocks:'ブロック',filter_all:'すべて',filter_pending:'未処理',filter_reviewed:'確認済',filter_dismissed:'却下',reporter:'報告者',target:'対象',reason:'理由',time:'日時',detail:'詳細',review:'確認',dismiss:'却下',delete_content:'コンテンツ削除',ban_user:'ユーザーBAN',confirm_ban:'ユーザーとすべてのデータを永久に削除しますか？',confirm_delete:'このコンテンツを削除しますか？',no_reports:'報告なし',invalid_pwd:'パスワードが違います',badge_pending:'未処理',badge_reviewed:'確認済',badge_dismissed:'却下',reason_offensive:'不適切',reason_spam:'スパム',reason_harassment:'嫌がらせ',reason_violence:'暴力',reason_misinformation:'誤情報',reason_other:'その他',view_content:'コンテンツ表示',hide_content:'閉じる',content_deleted:'コンテンツは削除されました',loading:'読み込み中...'},
ko:{reset_keys:"신원 키 재설정",reset_pending:"로그인 대기 중",reset_warning:"모든 기기에서 로그아웃됩니다. 이전 메시지를 읽지 못할 수 있으며 친구 인증이 다시 필요합니다. 사용자 이름을 정확히 입력하세요.",timeline_maintenance:"타임라인 관리",timeline_scope:"이 서버에 저장된 동영상의 누락된 표지를 채우고 검은 표지는 동영상 속 화면으로 교체합니다. 쓸 수 있는 화면이 없으면 검은 표지를 제거합니다.",repair_covers:"동영상 표지 복구",allow_all:"모든 게시물의 연합 타임라인 공개 허용",deny_all:"모든 게시물의 연합 타임라인 공개 금지",confirm_allow:"기존 타임라인 게시물을 모두 연합 타임라인에 공개할까요? 이전에 이 서버에서만 보이던 게시물도 포함됩니다.",confirm_deny:"기존 게시물이 연합 타임라인에 표시되지 않도록 할까요? 이 서버에서는 계속 볼 수 있습니다.",publish_off:"이 서버의 연합 타임라인 게시가 꺼져 있습니다. 서버 전체 게시를 활성화하면 허용된 게시물을 공유할 수 있습니다.",repair_running:"동영상 표지를 복구하는 중…",repair_done:"표지 복구가 완료되었습니다.",repair_stopped:"표지 복구가 중단되었습니다. 다시 시도할 수 있습니다.",cover_repaired:"복구됨",cover_skipped:"건너뜀",cover_unresolved:"추출 실패",visibility_changed:"업데이트된 게시물 수",last_online:"마지막 온라인 시간",enabled:"활성",disabled:"비활성",administration:"관리",overview:"개요",moderation:"신고",local_users:"로컬 사용자",groups_page:"그룹",federation_page:"연합 서버",status:"상태",empty:"기록 없음",password:"비밀번호",language:"언어",theme:"테마 전환",name:"이름",account:"계정",server_address:"서버 주소",federation_servers:"연합 타임라인 서버",enable:"활성화",disable:"비활성화",repair_all:"모든 친구 관계 복구",repair_user:"이 사용자의 친구 관계 복구",registered:"가입 일시",groups:"그룹",members:"멤버 수",previous:"이전",next:"다음",confirm_repair:"친구 관계를 복구할까요?",repair_count:"복구한 친구 관계",operation_failed:"작업 실패",login:'로그인',subtitle:'콘텐츠 관리 대시보드',logout:'로그아웃',users:'사용자',pending:'대기중',total_reports:'총 신고',blocks:'차단',filter_all:'전체',filter_pending:'대기중',filter_reviewed:'검토됨',filter_dismissed:'기각',reporter:'신고자',target:'대상',reason:'사유',time:'시간',detail:'상세',review:'검토',dismiss:'기각',delete_content:'콘텐츠 삭제',ban_user:'사용자 차단',confirm_ban:'사용자와 모든 데이터를 영구 삭제하시겠습니까?',confirm_delete:'이 콘텐츠를 삭제하시겠습니까?',no_reports:'신고 없음',invalid_pwd:'비밀번호 오류',badge_pending:'대기중',badge_reviewed:'검토됨',badge_dismissed:'기각',reason_offensive:'부적절',reason_spam:'스팸',reason_harassment:'괴롭힘',reason_violence:'폭력',reason_misinformation:'허위정보',reason_other:'기타',view_content:'콘텐츠 보기',hide_content:'닫기',content_deleted:'콘텐츠가 삭제되었습니다',loading:'로딩...'},
fr:{reset_keys:"Réinitialiser les clés",reset_pending:"Connexion en attente",reset_warning:"Tous les appareils seront déconnectés. Les anciens messages risquent de devenir illisibles. Vérifiez à nouveau les contacts. Saisissez le nom d’utilisateur exact.",timeline_maintenance:"Maintenance du fil",timeline_scope:"La réparation utilise les vidéos stockées sur ce serveur pour ajouter les couvertures manquantes et remplacer les couvertures noires. Une couverture noire est retirée si aucune autre image ne convient.",repair_covers:"Réparer les couvertures vidéo",allow_all:"Autoriser toutes les publications sur les fils fédérés",deny_all:"Interdire toutes les publications sur les fils fédérés",confirm_allow:"Autoriser toutes les publications existantes sur les fils fédérés ? Cela inclut celles qui étaient visibles uniquement sur ce serveur.",confirm_deny:"Retirer toutes les publications existantes des fils fédérés ? Elles resteront visibles sur ce serveur.",publish_off:"La publication fédérée est désactivée sur ce serveur. Les publications autorisées pourront être partagées après son activation.",repair_running:"Réparation des couvertures vidéo…",repair_done:"Réparation des couvertures terminée.",repair_stopped:"Réparation interrompue. Vous pouvez réessayer.",cover_repaired:"Réparées",cover_skipped:"Ignorées",cover_unresolved:"Échecs d’extraction",visibility_changed:"Publications modifiées",last_online:"Dernière mise en ligne",enabled:"Activé",disabled:"Désactivé",administration:"Administration",overview:"Vue d’ensemble",moderation:"Signalements",local_users:"Comptes locaux",groups_page:"Groupes",federation_page:"Serveurs fédérés",status:"État",empty:"Aucun résultat",password:"Mot de passe",language:"Langue",theme:"Changer le thème",name:"Nom",account:"Compte",server_address:"Adresse du serveur",federation_servers:"Serveurs de fils fédérés",enable:"Activer",disable:"Désactiver",repair_all:"Réparer toutes les relations",repair_user:"Réparer les relations de ce compte",registered:"Inscription",groups:"Groupes",members:"Membres",previous:"Précédent",next:"Suivant",confirm_repair:"Réparer les relations entre amis ?",repair_count:"Relations réparées",operation_failed:"Échec de l’opération",login:'Connexion',subtitle:'Modération de contenu',logout:'Déconnexion',users:'Utilisateurs',pending:'En attente',total_reports:'Signalements',blocks:'Blocages',filter_all:'Tous',filter_pending:'En attente',filter_reviewed:'Examiné',filter_dismissed:'Rejeté',reporter:'Signaleur',target:'Cible',reason:'Raison',time:'Date',detail:'Détail',review:'Examiner',dismiss:'Rejeter',delete_content:'Supprimer',ban_user:'Bannir',confirm_ban:'Supprimer définitivement cet utilisateur et toutes ses données ?',confirm_delete:'Supprimer ce contenu ?',no_reports:'Aucun signalement',invalid_pwd:'Mot de passe incorrect',badge_pending:'En attente',badge_reviewed:'Examiné',badge_dismissed:'Rejeté',reason_offensive:'Offensant',reason_spam:'Spam',reason_harassment:'Harcèlement',reason_violence:'Violence',reason_misinformation:'Désinformation',reason_other:'Autre',view_content:'Voir le contenu',hide_content:'Masquer',content_deleted:'Le contenu a été supprimé',loading:'Chargement...'},
de:{reset_keys:"Identitätsschlüssel zurücksetzen",reset_pending:"Anmeldung ausstehend",reset_warning:"Alle Geräte werden abgemeldet. Alte Nachrichten sind eventuell nicht mehr lesbar. Kontakte erneut prüfen. Zur Bestätigung den genauen Benutzernamen eingeben.",timeline_maintenance:"Chronik verwalten",timeline_scope:"Die Reparatur ergänzt fehlende Vorschaubilder und ersetzt schwarze Vorschaubilder durch geeignete Bilder aus lokal gespeicherten Videos. Wird kein geeignetes Bild gefunden, wird das schwarze Vorschaubild entfernt.",repair_covers:"Video-Vorschaubilder reparieren",allow_all:"Alle Beiträge in föderierten Chroniken erlauben",deny_all:"Alle Beiträge in föderierten Chroniken sperren",confirm_allow:"Alle bestehenden Beiträge für föderierte Chroniken freigeben? Das umfasst auch bisher nur auf diesem Server sichtbare Beiträge.",confirm_deny:"Alle bestehenden Beiträge für föderierte Chroniken sperren? Auf diesem Server bleiben sie sichtbar.",publish_off:"Die Veröffentlichung in föderierten Chroniken ist auf diesem Server deaktiviert. Freigegebene Beiträge können nach der Aktivierung geteilt werden.",repair_running:"Video-Vorschaubilder werden repariert…",repair_done:"Reparatur der Vorschaubilder abgeschlossen.",repair_stopped:"Reparatur abgebrochen. Du kannst sie erneut starten.",cover_repaired:"Repariert",cover_skipped:"Übersprungen",cover_unresolved:"Extraktion fehlgeschlagen",visibility_changed:"Aktualisierte Beiträge",last_online:"Zuletzt online",enabled:"Aktiv",disabled:"Inaktiv",administration:"Verwaltung",overview:"Übersicht",moderation:"Meldungen",local_users:"Lokale Konten",groups_page:"Gruppen",federation_page:"Föderierte Server",status:"Status",empty:"Keine Einträge",password:"Passwort",language:"Sprache",theme:"Design wechseln",name:"Name",account:"Konto",server_address:"Serveradresse",federation_servers:"Server für föderierte Chroniken",enable:"Aktivieren",disable:"Deaktivieren",repair_all:"Alle Freundschaften reparieren",repair_user:"Freundschaften dieses Kontos reparieren",registered:"Registriert",groups:"Gruppen",members:"Mitglieder",previous:"Zurück",next:"Weiter",confirm_repair:"Freundschaften reparieren?",repair_count:"Reparierte Freundschaften",operation_failed:"Vorgang fehlgeschlagen",login:'Anmelden',subtitle:'Inhaltsmoderation',logout:'Abmelden',users:'Benutzer',pending:'Ausstehend',total_reports:'Meldungen',blocks:'Blockiert',filter_all:'Alle',filter_pending:'Ausstehend',filter_reviewed:'Geprüft',filter_dismissed:'Abgelehnt',reporter:'Melder',target:'Ziel',reason:'Grund',time:'Zeit',detail:'Detail',review:'Prüfen',dismiss:'Ablehnen',delete_content:'Löschen',ban_user:'Sperren',confirm_ban:'Benutzer und alle Daten dauerhaft löschen?',confirm_delete:'Diesen Inhalt löschen?',no_reports:'Keine Meldungen',invalid_pwd:'Falsches Passwort',badge_pending:'Ausstehend',badge_reviewed:'Geprüft',badge_dismissed:'Abgelehnt',reason_offensive:'Anstößig',reason_spam:'Spam',reason_harassment:'Belästigung',reason_violence:'Gewalt',reason_misinformation:'Falschinfo',reason_other:'Sonstiges',view_content:'Inhalt anzeigen',hide_content:'Ausblenden',content_deleted:'Inhalt wurde gelöscht',loading:'Laden...'},
es:{reset_keys:"Restablecer claves",reset_pending:"Esperando inicio de sesión",reset_warning:"Se cerrarán todas las sesiones. Los mensajes antiguos podrían quedar ilegibles. Vuelve a verificar los contactos. Escribe el nombre de usuario exacto.",timeline_maintenance:"Mantenimiento de la cronología",timeline_scope:"La reparación usa vídeos almacenados en este servidor para añadir las portadas que faltan y sustituir las portadas negras. Si no se encuentra un fotograma utilizable, se retira la portada negra.",repair_covers:"Reparar las portadas de vídeo",allow_all:"Permitir todas las publicaciones en cronologías federadas",deny_all:"Impedir que todas las publicaciones aparezcan en cronologías federadas",confirm_allow:"¿Permitir todas las publicaciones existentes en cronologías federadas? Esto incluye las que antes solo eran visibles en este servidor.",confirm_deny:"¿Impedir que las publicaciones existentes aparezcan en cronologías federadas? Seguirán visibles en este servidor.",publish_off:"La publicación federada está desactivada en este servidor. Las publicaciones permitidas se podrán compartir cuando se active.",repair_running:"Reparando las portadas de vídeo…",repair_done:"Terminó la reparación de portadas.",repair_stopped:"Se interrumpió la reparación. Puedes volver a intentarlo.",cover_repaired:"Reparadas",cover_skipped:"Omitidas",cover_unresolved:"Errores de extracción",visibility_changed:"Publicaciones actualizadas",last_online:"Última conexión",enabled:"Habilitado",disabled:"Deshabilitado",administration:"Administración",overview:"Resumen",moderation:"Denuncias",local_users:"Usuarios locales",groups_page:"Grupos",federation_page:"Servidores federados",status:"Estado",empty:"Sin registros",password:"Contraseña",language:"Idioma",theme:"Cambiar tema",name:"Nombre",account:"Cuenta",server_address:"Dirección del servidor",federation_servers:"Servidores de cronologías federadas",enable:"Activar",disable:"Desactivar",repair_all:"Reparar todas las amistades",repair_user:"Reparar las amistades de esta cuenta",registered:"Registro",groups:"Grupos",members:"Miembros",previous:"Anterior",next:"Siguiente",confirm_repair:"¿Reparar las amistades?",repair_count:"Amistades reparadas",operation_failed:"La operación falló",login:'Iniciar sesión',subtitle:'Panel de moderación',logout:'Cerrar sesión',users:'Usuarios',pending:'Pendiente',total_reports:'Reportes',blocks:'Bloqueos',filter_all:'Todos',filter_pending:'Pendiente',filter_reviewed:'Revisado',filter_dismissed:'Descartado',reporter:'Reportador',target:'Objetivo',reason:'Razón',time:'Fecha',detail:'Detalle',review:'Revisar',dismiss:'Descartar',delete_content:'Eliminar',ban_user:'Banear',confirm_ban:'¿Eliminar permanentemente este usuario y todos sus datos?',confirm_delete:'¿Eliminar este contenido?',no_reports:'Sin reportes',invalid_pwd:'Contraseña incorrecta',badge_pending:'Pendiente',badge_reviewed:'Revisado',badge_dismissed:'Descartado',reason_offensive:'Ofensivo',reason_spam:'Spam',reason_harassment:'Acoso',reason_violence:'Violencia',reason_misinformation:'Desinformación',reason_other:'Otro',view_content:'Ver contenido',hide_content:'Ocultar',content_deleted:'El contenido ha sido eliminado',loading:'Cargando...'},
ru:{reset_keys:"Сбросить ключи",reset_pending:"Ожидается вход",reset_warning:"Все сеансы будут завершены. Старые сообщения могут стать недоступны. Повторно проверьте контакты. Введите точное имя пользователя.",timeline_maintenance:"Обслуживание ленты",timeline_scope:"Восстановление добавляет недостающие обложки и заменяет чёрные обложки подходящими кадрами из видео на этом сервере. Если подходящий кадр не найден, чёрная обложка удаляется.",repair_covers:"Восстановить обложки видео",allow_all:"Разрешить все публикации в федеративных лентах",deny_all:"Запретить все публикации в федеративных лентах",confirm_allow:"Разрешить показ всех существующих публикаций в федеративных лентах? Это касается и записей, ранее видимых только на этом сервере.",confirm_deny:"Запретить показ всех существующих публикаций в федеративных лентах? На этом сервере они останутся видимыми.",publish_off:"Публикация в федеративных лентах отключена на этом сервере. Разрешённые записи будут доступны после включения публикации.",repair_running:"Восстанавливаются обложки видео…",repair_done:"Восстановление обложек завершено.",repair_stopped:"Восстановление прервано. Его можно запустить снова.",cover_repaired:"Восстановлено",cover_skipped:"Пропущено",cover_unresolved:"Ошибки извлечения",visibility_changed:"Обновлено публикаций",last_online:"Последний выход в сеть",enabled:"Включён",disabled:"Отключён",administration:"Управление",overview:"Обзор",moderation:"Жалобы",local_users:"Локальные пользователи",groups_page:"Группы",federation_page:"Федеративные серверы",status:"Статус",empty:"Нет записей",password:"Пароль",language:"Язык",theme:"Сменить тему",name:"Название",account:"Аккаунт",server_address:"Адрес сервера",federation_servers:"Серверы федеративных лент",enable:"Включить",disable:"Отключить",repair_all:"Восстановить все связи друзей",repair_user:"Восстановить связи этого пользователя",registered:"Дата регистрации",groups:"Группы",members:"Участники",previous:"Назад",next:"Далее",confirm_repair:"Восстановить связи друзей?",repair_count:"Восстановлено связей",operation_failed:"Ошибка операции",login:'Войти',subtitle:'Панель модерации',logout:'Выход',users:'Пользователи',pending:'Ожидает',total_reports:'Жалобы',blocks:'Блокировки',filter_all:'Все',filter_pending:'Ожидает',filter_reviewed:'Рассмотрено',filter_dismissed:'Отклонено',reporter:'Отправитель',target:'Цель',reason:'Причина',time:'Дата',detail:'Подробности',review:'Рассмотреть',dismiss:'Отклонить',delete_content:'Удалить',ban_user:'Забанить',confirm_ban:'Удалить пользователя и все данные навсегда?',confirm_delete:'Удалить контент?',no_reports:'Нет жалоб',invalid_pwd:'Неверный пароль',badge_pending:'Ожидает',badge_reviewed:'Рассмотрено',badge_dismissed:'Отклонено',reason_offensive:'Оскорбление',reason_spam:'Спам',reason_harassment:'Травля',reason_violence:'Насилие',reason_misinformation:'Дезинфо',reason_other:'Другое',view_content:'Просмотр',hide_content:'Скрыть',content_deleted:'Контент был удалён',loading:'Загрузка...'}
};
let L='en',token=localStorage.getItem('admin_token');
function t(k){return(I[L]||I.en)[k]||k}
function setLang(l){L=l;localStorage.setItem('admin_lang',l);renderAll()}
function $(id){return document.getElementById(id)}
async function api(path,opt={}){
  const h={'Content-Type':'application/json'};
  if(token)h['Authorization']='Bearer '+token;
  const r=await fetch(BASE+'/api'+path,{...opt,headers:{...h,...(opt.headers||{})}});
  if(!r.ok){if(r.status===401&&path!=='/login')doLogout();throw new Error(t('operation_failed'))}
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
const pages={
  overview:{label:'overview',icon:'▦'},
  moderation:{label:'moderation',icon:'⚑'},
  users:{label:'local_users',icon:'♙'},
  groups:{label:'groups_page',icon:'▤'},
  timeline:{label:'timeline_maintenance',icon:'▤'},
  federation:{label:'federation_page',icon:'◎'},
};
let page='overview';
function showApp(){
  $('pwd').value='';
  $('login').style.display='none';
  $('app').style.display='grid';
  openPage();
}
function renderLogin(){
  $('login-subtitle').textContent=t('administration');
  $('login-btn').textContent=t('login');
  $('pwd').placeholder=t('password');
  $('pwd').setAttribute('aria-label',t('password'));
  $('login-err').textContent='';
}
function openPage(){
  const requested=location.hash.slice(1);
  page=Object.hasOwn(pages,requested)?requested:'overview';
  renderAll();
  if(page==='overview')loadStats();
  if(page==='moderation')loadData();
  if(page==='users'||page==='groups')loadDirectory(page,offsets[page]);
  if(page==='federation')loadFederation();
  clearTimeout(timelinePoll);
  if(page==='timeline')loadTimelineMaintenance();
}
window.addEventListener('hashchange',()=>{
  if(!token)return;
  openPage();
  $('page-title').focus();
});
let stats=null,reports=[],curFilter='pending',reportRequest=0;
async function loadStats(){
  const result=await loadPageData('/stats','stats');
  if(result){stats=result;renderStats()}
}
async function loadData(){
  const request=++reportRequest;
  const result=await loadPageData('/reports?status='+curFilter,'reports');
  if(result&&request===reportRequest){reports=result;renderReports()}
}
async function loadPageData(path,region){
  try{return await api(path)}
  catch{
    if(token)$(region).innerHTML=emptyState('operation_failed');
    return null;
  }
}
function emptyState(message){
  return `<div class="empty">${t(message)}</div>`;
}
function formatDate(timestamp){return new Date(timestamp).toLocaleString(L)}
function formatNumber(number){return new Intl.NumberFormat(L).format(number)}
function renderAll(){
  document.documentElement.lang=L;
  renderLogin();
  $('brand-caption').textContent=t('administration');
  $('breadcrumb').textContent=t('administration');
  $('page-title').textContent=t(pages[page].label);
  $('navigation').innerHTML=Object.entries(pages).map(([key,entry])=>
    `<a href="#${key}" ${page===key?'aria-current="page"':''}><span class="nav-icon" aria-hidden="true">${entry.icon}</span>${t(entry.label)}</a>`).join('');
  document.querySelectorAll('[data-page]').forEach(panel=>{panel.hidden=panel.dataset.page!==page});
  const select=$('lang-sel');
  const names=new Intl.DisplayNames([L],{type:'language'});
  select.replaceChildren(...Object.keys(I).map(code=>new Option(names.of(code),code,false,code===L)));
  select.setAttribute('aria-label',t('language'));
  $('theme-btn').setAttribute('aria-label',t('theme'));
  $('theme-btn').title=t('theme');
  $('logout-btn').textContent=t('logout');
  renderStats();
  renderReports();
  renderDirectory('users');
  renderDirectory('groups');
  renderFederation();
  renderTimelineMaintenance();
}
function renderStats(){
  const metrics=[['users','local_users','users'],['reports_pending','pending','moderation'],['reports_total','total_reports','moderation'],['blocks','blocks',null]];
  $('stats').innerHTML=metrics.map(([field,label,link])=>{
    const element=link?'a':'div';
    return `<${element} class="stat-card" ${link?`href="#${link}"`:''}>
      <div class="label">${t(label)}</div><div class="num">${stats?formatNumber(stats[field]):'—'}</div>
    </${element}>`;
  }).join('');
  $('shortcuts').innerHTML=['moderation','users','groups','timeline','federation'].map(key=>
    `<a href="#${key}"><span class="nav-icon" aria-hidden="true">${pages[key].icon}</span><strong>${t(pages[key].label)}</strong><span class="shortcut-arrow" aria-hidden="true">→</span></a>`).join('');
}
function renderReports(){
  // Filters
  const fk=[['pending','filter_pending'],['all','filter_all'],['reviewed','filter_reviewed'],['dismissed','filter_dismissed']];
  $('filters').innerHTML=fk.map(([v,k])=>`<button class="filter-btn${curFilter===v?' active':''}" onclick="setFilter('${v}')">${t(k)}</button>`).join('');
  // Reports
  if(!reports.length){$('reports').innerHTML=`<div class="empty">${t('no_reports')}</div>`;return}
  $('reports').innerHTML=reports.map(r=>{
    const badge=r.status==='pending'?'badge-pending':r.status==='reviewed'?'badge-reviewed':'badge-dismissed';
    const reasonKey='reason_'+(r.reason||'other');
    const ts=formatDate(r.created_at);
    const canAct=r.status==='pending';
    const canDel=r.target_type==='moment'||r.target_type==='timeline_post';
    const canPreview=r.target_type==='moment'||r.target_type==='timeline_post'||r.target_type==='user';
    return `<div class="report-card">
      <div class="report-head">
        <div><span class="badge badge-type">${esc(r.target_type)}</span> <span class="badge ${badge}">${esc(t('badge_'+r.status))}</span>
        <div class="report-meta"><span>${t('reporter')}: ${esc(r.reporter_id.slice(0,8))}…</span><span>${t('target')}: ${esc(r.target_id)}</span><span>${t('reason')}: ${esc(t(reasonKey))}</span><span>${t('time')}: ${ts}</span></div></div>
      </div>
      ${r.detail?`<div class="report-detail">${esc(r.detail)}</div>`:''}
      <div class="report-actions">
        ${canPreview?`<button class="preview-toggle" id="pbtn-${r.id}" data-action="preview" data-report="${r.id}">${t('view_content')}</button>`:''}
        ${canAct?`<button class="btn btn-sm btn-success" onclick="actReview(${r.id})">${t('review')}</button>
        <button class="btn btn-sm btn-warn" onclick="actDismiss(${r.id})">${t('dismiss')}</button>`:''}
        ${canDel?`<button class="btn btn-sm btn-danger" data-action="delete" data-report="${r.id}">${t('delete_content')}</button>`:''}
        ${r.target_type==='user'?`<button class="btn btn-sm btn-danger" data-action="ban" data-report="${r.id}">${t('ban_user')}</button>`:''}
      </div>
      <div class="content-preview" id="preview-${r.id}"></div>
    </div>`}).join('');
}
const directory={users:null,groups:null};
const offsets={users:0,groups:0};
const directoryRegions={users:'directory',groups:'group-directory'};
async function loadDirectory(kind,offset){
  const result=await loadPageData('/directory?offset='+offset,directoryRegions[kind]);
  if(!result)return;
  directory[kind]=result;
  offsets[kind]=offset;
  renderDirectory(kind);
}
function grid(headers,rows){
  if(!rows.length)return emptyState('empty');
  return `<div class="table-scroll"><table><thead><tr>${headers.map(key=>`<th scope="col">${key?t(key):''}</th>`).join('')}</tr></thead><tbody>${
    rows.map(cells=>`<tr>${cells.map(cell=>`<td>${cell}</td>`).join('')}</tr>`).join('')
  }</tbody></table></div>`;
}
function renderDirectory(kind){
  const data=directory[kind];
  if(!data)return;
  const offset=offsets[kind];
  const isUsers=kind==='users';
  const rows=isUsers?data.users.map((user,index)=>[
    `<strong>${esc(user.username)}</strong>`,formatDate(user.created_at),
    user.last_online_at == null ? '—' : formatDate(user.last_online_at),
    `<button class="btn btn-sm" data-repair="${index}">${t('repair_user')}</button>
     <button class="btn btn-sm btn-warn" data-reset-keys="${index}" ${user.reset_pending?'disabled':''}>${t(user.reset_pending?'reset_pending':'reset_keys')}</button>`,
  ]):data.groups.map(group=>[`<strong>${esc(group.name)}</strong>`,formatNumber(group.member_count)]);
  const hasNext=isUsers?data.users.length===50:offset+data.groups.length<data.group_count;
  $(directoryRegions[kind]).innerHTML=`<div class="panel">
    <div class="panel-bar">${isUsers
      ?`<button class="btn btn-sm btn-primary" data-repair="all">${t('repair_all')}</button>`
      :`<strong>${formatNumber(data.group_count)} ${t('groups')}</strong>`
    }</div>
    ${grid(isUsers?['account','registered','last_online',null]:['name','members'],rows)}
    <div class="pager">
      <button class="btn btn-sm" data-offset="${offset-50}" ${offset===0?'disabled':''}>${t('previous')}</button>
      <button class="btn btn-sm" data-offset="${offset+50}" ${hasNext?'':'disabled'}>${t('next')}</button>
    </div>
  </div>`;
}
for(const [kind,region] of Object.entries(directoryRegions)){
  $(region).addEventListener('click',async event=>{
    const button=event.target.closest('button');
    if(!button||button.disabled)return;
    if(button.dataset.offset!==undefined){
      button.disabled=true;
      await loadDirectory(kind,Number(button.dataset.offset));
      button.disabled=false;
      return;
    }
    if(kind==='users' && button.dataset.resetKeys!==undefined){
      const user=directory.users.users[Number(button.dataset.resetKeys)];
      if(!user || prompt(user.username+'\n'+t('reset_warning'))!==user.username)return;
      button.disabled=true;
      try{
        await api('/users/'+encodeURIComponent(user.id)+'/reset-keys',{method:'POST',body:JSON.stringify({username:user.username})});
        await loadDirectory('users',offsets.users);
      }catch{alert(t('operation_failed'))}
      finally{button.disabled=false}
      return;
    }
    if(kind!=='users'||button.dataset.repair===undefined||!confirm(t('confirm_repair')))return;
    const user=directory.users.users[Number(button.dataset.repair)];
    button.disabled=true;
    try{
      const result=await api('/friends/repair',{method:'POST',body:JSON.stringify(user?{user_id:user.id}:{})});
      alert(t('repair_count')+' '+result.repaired);
    }catch{alert(t('operation_failed'))}
    finally{button.disabled=false}
  });
}
let federationServers;
async function loadFederation(){
  const result=await loadPageData('/federation/servers','federation');
  if(result){federationServers=result;renderFederation()}
}
function renderFederation(){
  if(!federationServers)return;
  const rows=Object.entries(federationServers).map(([domain,enabled],index)=>[
    `<strong>${esc(domain)}</strong>`,
    `<span class="badge ${enabled?'badge-reviewed':'badge-dismissed'}">${t(enabled?'enabled':'disabled')}</span>`,
    `<button type="button" class="btn btn-sm" data-server="${index}">${t(enabled?'disable':'enable')}</button>`,
  ]);
  $('federation').innerHTML=`<div class="panel">
    <form id="federation-form" class="panel-bar source-form">
      <label>${t('server_address')} <input class="input" name="domain" required maxlength="253" placeholder="example.com"></label>
      <button class="btn btn-sm btn-primary">${t('enable')}</button>
    </form>
    ${grid(['server_address','status',null],rows)}
  </div>`;
}
async function setFederationServer(domain,enabled,button){
  button.disabled=true;
  try{
    await api('/federation/servers',{method:'POST',body:JSON.stringify({domain,enabled})});
    await loadFederation();
  }catch{alert(t('operation_failed'))}
  finally{button.disabled=false}
}
$('federation').addEventListener('submit',event=>{
  event.preventDefault();
  const form=event.target;
  if(form.id==='federation-form')setFederationServer(new FormData(form).get('domain'),true,form.querySelector('button'));
});
$('federation').addEventListener('click',event=>{
  const button=event.target.closest('[data-server]');
  if(!button)return;
  const [domain,enabled]=Object.entries(federationServers)[Number(button.dataset.server)];
  setFederationServer(domain,!enabled,button);
});
let timelineMaintenance=null,timelinePoll,timelineBusy=false,timelineError=false,timelineStatusError=false,timelineRequest=0,visibilityResult=null;
function renderTimelineMaintenance(){
  $('timeline-scope').textContent=t('timeline_scope');
  const publishing=$('timeline-publishing');
  publishing.textContent=t('publish_off');
  publishing.hidden=timelineMaintenance?.publish_timeline!==false;
  const repair=timelineMaintenance?.repair;
  for(const [id,label,disabled] of [
    ['repair-covers','repair_covers',timelineBusy||repair?.running],
    ['allow-all','allow_all',timelineBusy],
    ['deny-all','deny_all',timelineBusy],
  ]){
    $(id).textContent=t(label);
    $(id).disabled=Boolean(disabled);
  }
  $('cover-progress').textContent=repair&&(repair.running||repair.completed)
    ? [t(repair.running?'repair_running':repair.failed?'repair_stopped':'repair_done'),
       ...[['cover_repaired','repaired'],['cover_skipped','skipped'],['cover_unresolved','unresolved']]
          .map(([label,key])=>t(label)+' '+formatNumber(repair[key]))].join(' · ')
    : '';
  $('visibility-result').textContent=(timelineError||timelineStatusError)?t('operation_failed')
    : visibilityResult===null?'':t('visibility_changed')+' '+formatNumber(visibilityResult);
}
function scheduleTimelinePoll(){
  clearTimeout(timelinePoll);
  if(token&&page==='timeline'&&timelineMaintenance?.repair.running){
    timelinePoll=setTimeout(loadTimelineMaintenance,1500);
  }
}
async function loadTimelineMaintenance(){
  if(!token||page!=='timeline'||timelineBusy)return;
  const request=++timelineRequest;
  try{
    const result=await api('/timeline');
    if(request!==timelineRequest)return;
    timelineMaintenance=result;
    timelineStatusError=false;
  }catch{
    if(request!==timelineRequest)return;
    timelineStatusError=true;
  }
  renderTimelineMaintenance();
  scheduleTimelinePoll();
}
async function runTimelineAction(federate){
  if(timelineBusy)return;
  const covers=federate===undefined;
  if(!covers&&!confirm(t(federate?'confirm_allow':'confirm_deny')))return;
  clearTimeout(timelinePoll);
  ++timelineRequest;
  timelineBusy=true;
  timelineError=false;
  timelineStatusError=false;
  visibilityResult=null;
  renderTimelineMaintenance();
  try{
    if(covers){
      timelineMaintenance=await api('/timeline/covers',{method:'POST'});
    }else{
      const result=await api('/timeline/visibility',{method:'POST',body:JSON.stringify({federate})});
      if(timelineMaintenance)timelineMaintenance.publish_timeline=result.publish_timeline;
      visibilityResult=result.changed;
    }
  }catch{
    timelineError=true;
  }finally{
    timelineBusy=false;
    renderTimelineMaintenance();
    if(!timelineMaintenance)loadTimelineMaintenance();
    else scheduleTimelinePoll();
  }
}
$('repair-covers').onclick=()=>runTimelineAction();
$('allow-all').onclick=()=>runTimelineAction(true);
$('deny-all').onclick=()=>runTimelineAction(false);
function esc(value){return String(value??'').replace(/[&<>"']/g,char=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[char]))}
$('reports').addEventListener('click',event=>{
  const button=event.target.closest('[data-action]');
  if(!button)return;
  const report=reports.find(item=>String(item.id)===button.dataset.report);
  if(!report)return;
  const id=encodeURIComponent(report.target_id);
  if(button.dataset.action==='preview')togglePreview(report.target_type,id,report.id);
  if(button.dataset.action==='delete')actDelete(report.target_type,id);
  if(button.dataset.action==='ban')actBan(id);
});
function setFilter(f){curFilter=f;loadData()}
async function actReview(id){try{await api(`/reports/${id}/review`,{method:'POST'});loadData()}catch(e){alert(e.message)}}
async function actDismiss(id){try{await api(`/reports/${id}/dismiss`,{method:'POST'});loadData()}catch(e){alert(e.message)}}
async function actDelete(type,id){if(!confirm(t('confirm_delete')))return;try{await api(`/content/${type}/${id}`,{method:'DELETE'});loadData()}catch(e){alert(e.message)}}
async function actBan(id){if(!confirm(t('confirm_ban')))return;try{await api(`/users/${id}/ban`,{method:'POST'});loadData()}catch(e){alert(e.message)}}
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
    data.images.forEach(u=>{html+=`<img src="${esc(u)}" data-lightbox onerror="this.style.display='none'">`;});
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
      else html+=`<img src="${esc(m.url)}" data-lightbox onerror="this.style.display='none'">`;
    });
    html+='</div>';
  }
  // Time
  if(data.created_at)html+=`<div class="preview-time">${t('time')}: ${new Date(data.created_at).toLocaleString()}</div>`;
  box.innerHTML=html;
}
$('reports').addEventListener('click',event=>{
  const image=event.target.closest('img[data-lightbox]');
  if(!image)return;
  const overlay=document.createElement('div');
  const enlarged=document.createElement('img');
  overlay.className='lightbox';
  enlarged.src=image.src;
  overlay.appendChild(enlarged);
  overlay.addEventListener('click',()=>overlay.remove());
  document.body.appendChild(overlay);
});
// Theme
let curTheme=localStorage.getItem('admin_theme')||(window.matchMedia('(prefers-color-scheme:light)').matches?'light':'dark');
function applyTheme(th){curTheme=th;document.documentElement.setAttribute('data-theme',th);localStorage.setItem('admin_theme',th);const btn=$('theme-btn');if(btn)btn.textContent=th==='dark'?'☀️':'🌙'}
function toggleTheme(){applyTheme(curTheme==='dark'?'light':'dark')}
applyTheme(curTheme);
// Init
const savedLang=localStorage.getItem('admin_lang');
L=Object.hasOwn(I,savedLang)?savedLang:(navigator.language.split('-')[0] in I?navigator.language.split('-')[0]:'en');
if(token){showApp()}else{showLogin()}
</script>
</body>
</html>"##;
