(() => {
  if (window.top !== window) return;
  const SITE_NAME = __SITE_NAME_JSON__;
  const LOGIN_URL = __LOGIN_URL_JSON__;
  const XK_ORIGIN = __XK_ORIGIN_JSON__;
  const API_PREFIX = __API_PREFIX_JSON__;
  const onCourseSite = () => {
    if (location.origin !== XK_ORIGIN) return false;
    if (!API_PREFIX || API_PREFIX === '/') return true;
    const prefix = API_PREFIX.replace(/\/+$/, '');
    return location.pathname === prefix || location.pathname.startsWith(prefix + '/');
  };
  const install = () => {
    if (!document.body || document.getElementById('wisedu-site-auth-bar')) return;
    const bar = document.createElement('div');
    bar.id = 'wisedu-site-auth-bar';
    bar.style.cssText = 'position:fixed;bottom:12px;left:12px;right:12px;z-index:2147483647;padding:14px;background:#eef5ff;color:#183550;border:2px solid #3478f6;border-radius:8px;font:15px sans-serif;box-shadow:0 2px 10px #888';
    const note = document.createElement('span');
    note.textContent = '独立授权窗口：完成 ' + SITE_NAME + ' 的校园网认证后，返回选课页。会话仅用于本次运行，不读取常用浏览器数据。 ';
    bar.appendChild(note);
    const link = document.createElement('a');
    link.href = LOGIN_URL;
    link.textContent = '返回选课页';
    link.style.cssText = 'color:#174fa0;margin-right:14px';
    bar.appendChild(link);
    if (onCourseSite()) {
      const button = document.createElement('button');
      button.type = 'button';
      button.textContent = '完成授权并检测';
      button.style.cssText = 'padding:8px 14px;background:#2365cf;color:white;border:0;border-radius:5px;cursor:pointer';
      button.onclick = () => {
        button.disabled = true;
        button.textContent = '正在交给桌面程序检测…';
        window.ipc.postMessage('wisedu-complete-site-auth');
      };
      bar.appendChild(button);
    }
    document.body.appendChild(bar);
  };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', install);
  else install();
})();
