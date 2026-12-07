//! 站点配置：把「校园网认证」与「教务选课系统」的地址和目录索引分离开。
//!
//! 默认值对应大连东软信息学院（DNUI），其他学校可以在程序内“站点配置”页
//! 修改，无需重新编译。配置会随偏好一起保存在 `%LOCALAPPDATA%` 下。

use std::sync::{OnceLock, RwLock};

use anyhow::{Context, Result, bail};
use reqwest::Url;
use serde::{Deserialize, Serialize};

pub const DEFAULT_SITE_NAME: &str = "大连东软信息学院";
pub const DEFAULT_VPN_PORTAL: &str = "https://vpn.neuedu.com";
pub const DEFAULT_XK_ORIGIN: &str = "https://xk.neusoft.edu.cn";
pub const DEFAULT_API_PREFIX: &str = "/xsxk";
pub const DEFAULT_LOGIN_PATH: &str = "/profile/index.html";
pub const DEFAULT_AUTH_DOMAINS: &str = "neusoft.edu.cn, neuedu.com";

/// 站点配置。
///
/// * `vpn_portal`：校园网/VPN 认证入口，仅用于打开认证窗口和识别网关，可为空。
/// * `xk_origin`：选课系统协议 + 域名（+ 端口），例如 <https://xk.example.edu.cn>。
/// * `api_prefix`：选课系统接口目录，例如 `/xsxk`；根目录填 `/`。
/// * `login_path`：登录页相对接口目录的路径，例如 `/profile/index.html`。
/// * `auth_domains`：认证窗口额外允许导航的域名后缀，逗号/空格分隔。
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SiteConfig {
    pub name: String,
    pub vpn_portal: String,
    pub xk_origin: String,
    pub api_prefix: String,
    pub login_path: String,
    pub auth_domains: String,
}

impl Default for SiteConfig {
    fn default() -> Self {
        Self {
            name: DEFAULT_SITE_NAME.to_owned(),
            vpn_portal: DEFAULT_VPN_PORTAL.to_owned(),
            xk_origin: DEFAULT_XK_ORIGIN.to_owned(),
            api_prefix: DEFAULT_API_PREFIX.to_owned(),
            login_path: DEFAULT_LOGIN_PATH.to_owned(),
            auth_domains: DEFAULT_AUTH_DOMAINS.to_owned(),
        }
    }
}

impl SiteConfig {
    /// 校验并规范化配置，返回可直接保存/应用的新配置。
    pub fn normalized(self) -> Result<Self> {
        let name = match self.name.trim() {
            "" => "教务系统".to_owned(),
            value => value.to_owned(),
        };
        let xk_origin = normalize_origin(&self.xk_origin, "抢课系统地址")?;
        let vpn_portal = normalize_portal(&self.vpn_portal)?;
        let api_prefix = normalize_path(&self.api_prefix, "抢课系统目录", DEFAULT_API_PREFIX)?;
        let login_path = normalize_path(&self.login_path, "登录页路径", DEFAULT_LOGIN_PATH)?;
        let auth_domains = normalize_domains(&self.auth_domains);
        Ok(Self {
            name,
            vpn_portal,
            xk_origin,
            api_prefix,
            login_path,
            auth_domains,
        })
    }

    /// 选课系统主机名（不含端口）。
    pub fn xk_host(&self) -> String {
        Url::parse(&self.xk_origin)
            .ok()
            .and_then(|url| url.host_str().map(str::to_owned))
            .unwrap_or_default()
    }

    /// 选课系统接口根地址，例如 `https://xk.example.edu.cn/xsxk`。
    pub fn api_base(&self) -> String {
        if self.api_prefix == "/" {
            self.xk_origin.clone()
        } else {
            format!("{}{}", self.xk_origin, self.api_prefix)
        }
    }

    /// 登录页完整地址。
    pub fn login_url(&self) -> String {
        format!("{}{}", self.api_base(), self.login_path)
    }

    /// 认证窗口的起始地址：优先校园网认证入口，其次选课登录页。
    pub fn auth_start_url(&self) -> String {
        if self.vpn_portal.is_empty() {
            self.login_url()
        } else {
            self.vpn_portal.clone()
        }
    }

    /// 校园网认证网关主机名。
    pub fn vpn_host(&self) -> Option<String> {
        Url::parse(&self.vpn_portal)
            .ok()
            .and_then(|url| url.host_str().map(str::to_owned))
    }

    /// 认证窗口允许导航的主机名。
    pub fn allows_auth_host(&self, host: &str) -> bool {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        if host.is_empty() {
            return false;
        }
        if Some(host.as_str()) == self.vpn_host().as_deref() || self.xk_host() == host {
            return true;
        }
        self.auth_domain_list()
            .iter()
            .any(|domain| host == domain.as_str() || host.ends_with(&format!(".{domain}")))
    }

    /// 解析后的额外认证域名列表。
    pub fn auth_domain_list(&self) -> Vec<String> {
        self.auth_domains
            .split(|ch: char| ch == ',' || ch == ';' || ch.is_whitespace())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| value.trim_start_matches("*.").trim_start_matches('.').to_ascii_lowercase())
            .filter(|value| is_domain(value))
            .collect()
    }

    /// 将接口相对路径拼成完整 URL，例如 `auth/captcha`。
    pub fn api_url(&self, relative: &str) -> String {
        format!(
            "{}/{}",
            self.api_base(),
            relative.trim_start_matches('/')
        )
    }

    /// 诊断信息中允许显示的接口路径。
    pub fn known_api_paths(&self) -> Vec<String> {
        [
            "profile/index.html",
            "auth/captcha",
            "auth/login",
            "elective/user",
            "elective/grablessons",
            "elective/clazz/list",
            "elective/clazz/add",
            "elective/clazz/del",
            "web/now",
            "error",
        ]
        .iter()
        .map(|path| format!("{}/{}", self.api_prefix.trim_end_matches('/'), path))
        .chain(std::iter::once("/error".to_owned()))
        .collect()
    }
}

fn is_domain(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'.')
        && !value.starts_with('.')
        && !value.ends_with('.')
        && !value.contains("..")
}

fn normalize_domains(value: &str) -> String {
    let domains: Vec<String> = value
        .split(|ch: char| ch == ',' || ch == ';' || ch.is_whitespace())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.trim_start_matches("*.").trim_start_matches('.').to_ascii_lowercase())
        .filter(|value| is_domain(value))
        .fold(Vec::new(), |mut list, domain| {
            if !list.contains(&domain) {
                list.push(domain);
            }
            list
        });
    if domains.is_empty() {
        DEFAULT_AUTH_DOMAINS.to_owned()
    } else {
        domains.join(", ")
    }
}

fn normalize_origin(value: &str, label: &str) -> Result<String> {
    let value = value.trim();
    if value.is_empty() {
        bail!("{label}不能为空");
    }
    let url = Url::parse(value).with_context(|| format!("{label}格式无效：{value}"))?;
    if url.scheme() != "https" {
        bail!("{label}必须使用 https://（当前为 {}）", url.scheme());
    }
    if !url.username().is_empty() || url.password().is_some() {
        bail!("{label}不能包含用户名或密码");
    }
    if url.query().is_some() || url.fragment().is_some() {
        bail!("{label}只需要协议、域名和可选端口，不要附加查询参数");
    }
    if url.path() != "/" {
        bail!("{label}只需要协议、域名和可选端口，目录请填在“抢课系统目录”");
    }
    if url.host_str().is_none_or(str::is_empty) {
        bail!("{label}缺少域名");
    }
    Ok(url.origin().ascii_serialization())
}

fn normalize_portal(value: &str) -> Result<String> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(String::new());
    }
    let url = Url::parse(value).with_context(|| format!("校园网认证地址格式无效：{value}"))?;
    if url.scheme() != "https" {
        bail!("校园网认证地址必须使用 https://");
    }
    if !url.username().is_empty() || url.password().is_some() {
        bail!("校园网认证地址不能包含用户名或密码");
    }
    if url.host_str().is_none_or(str::is_empty) {
        bail!("校园网认证地址缺少域名");
    }
    Ok(url.as_str().trim_end_matches('/').to_owned())
}

fn normalize_path(value: &str, label: &str, fallback: &str) -> Result<String> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(fallback.to_owned());
    }
    if !value.starts_with('/') {
        bail!("{label}必须以 / 开头，例如 {fallback}");
    }
    if value
        .chars()
        .any(|ch| ch.is_whitespace() || matches!(ch, '?' | '#' | '\\'))
        || value.split('/').any(|part| part == "..")
    {
        bail!("{label}只能包含普通路径字符，不能带查询参数或 ..");
    }
    let trimmed = value.trim_end_matches('/');
    Ok(if trimmed.is_empty() {
        "/".to_owned()
    } else {
        trimmed.to_owned()
    })
}

static SITE: OnceLock<RwLock<SiteConfig>> = OnceLock::new();

fn site_lock() -> &'static RwLock<SiteConfig> {
    SITE.get_or_init(|| RwLock::new(SiteConfig::default()))
}

/// 当前生效的站点配置。
pub fn current() -> SiteConfig {
    site_lock()
        .read()
        .map(|config| config.clone())
        .unwrap_or_default()
}

/// 校验并应用新的站点配置。
pub fn install(config: SiteConfig) -> Result<()> {
    let config = config.normalized()?;
    *site_lock()
        .write()
        .map_err(|_| anyhow::anyhow!("站点配置状态异常"))? = config;
    Ok(())
}

/// 判断 URL 主机是否属于配置的校园网认证网关。
pub fn is_vpn_url(url: &Url) -> bool {
    let config = current();
    config
        .vpn_host()
        .is_some_and(|host| url.host_str() == Some(host.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_dnui() {
        let site = SiteConfig::default().normalized().unwrap();
        assert_eq!(site.xk_origin, "https://xk.neusoft.edu.cn");
        assert_eq!(site.api_base(), "https://xk.neusoft.edu.cn/xsxk");
        assert_eq!(
            site.login_url(),
            "https://xk.neusoft.edu.cn/xsxk/profile/index.html"
        );
        assert_eq!(site.vpn_host().as_deref(), Some("vpn.neuedu.com"));
        assert!(site.allows_auth_host("cas.neusoft.edu.cn"));
        assert!(site.allows_auth_host("vpn.neuedu.com"));
        assert!(!site.allows_auth_host("neusoft.edu.cn.evil.test"));
    }

    #[test]
    fn custom_site_separates_auth_and_course_paths() {
        let site = SiteConfig {
            name: "示例大学".to_owned(),
            vpn_portal: "https://vpn.example.edu.cn/portal".to_owned(),
            xk_origin: "https://jw.example.edu.cn".to_owned(),
            api_prefix: "/jwxt/".to_owned(),
            login_path: "/login/index.html".to_owned(),
            auth_domains: "example.edu.cn, cas.example.edu.cn".to_owned(),
        }
        .normalized()
        .unwrap();
        assert_eq!(site.api_base(), "https://jw.example.edu.cn/jwxt");
        assert_eq!(
            site.login_url(),
            "https://jw.example.edu.cn/jwxt/login/index.html"
        );
        assert_eq!(
            site.api_url("auth/captcha"),
            "https://jw.example.edu.cn/jwxt/auth/captcha"
        );
        assert_eq!(
            site.auth_start_url(),
            "https://vpn.example.edu.cn/portal"
        );
        assert!(site.allows_auth_host("sso.example.edu.cn"));
        assert!(!site.allows_auth_host("notexample.edu.cn"));
    }

    #[test]
    fn rejects_unsafe_or_ambiguous_values() {
        for (origin, prefix) in [
            ("http://xk.neusoft.edu.cn", "/xsxk"),
            ("https://xk.neusoft.edu.cn/xsxk", "/xsxk"),
            ("https://user@xk.neusoft.edu.cn", "/xsxk"),
            ("https://xk.neusoft.edu.cn", "../xsxk"),
            ("https://xk.neusoft.edu.cn", "xsxk"),
        ] {
            let site = SiteConfig {
                xk_origin: origin.to_owned(),
                api_prefix: prefix.to_owned(),
                ..SiteConfig::default()
            };
            assert!(site.normalized().is_err(), "{origin} {prefix}");
        }
    }

    #[test]
    fn root_prefix_and_empty_portal_are_supported() {
        let site = SiteConfig {
            vpn_portal: String::new(),
            xk_origin: "https://jw.example.edu.cn".to_owned(),
            api_prefix: "/".to_owned(),
            ..SiteConfig::default()
        }
        .normalized()
        .unwrap();
        assert_eq!(site.api_base(), "https://jw.example.edu.cn");
        assert_eq!(site.auth_start_url(), site.login_url());
        assert!(site.vpn_host().is_none());
    }
}
