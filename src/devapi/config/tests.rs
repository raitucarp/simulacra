use super::*;
use std::collections::HashMap;

fn env_of(pairs: &[(&str, &str)]) -> EnvOverride {
    let map: HashMap<String, String> = pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    EnvOverride::read(&|key| map.get(key).cloned())
}

const ON: DevApiPrefs = DevApiPrefs { developer_mode: true, api_enabled: true, http_port: 5000, tcp_port: 5001 };

#[test]
fn the_server_needs_developer_mode_and_the_api_switch() {
    let env = EnvOverride::default();
    assert!(resolve(DevApiPrefs { developer_mode: false, ..ON }, &env, "t", None).is_none());
    assert!(resolve(DevApiPrefs { api_enabled: false, ..ON }, &env, "t", None).is_none());
    let config = resolve(ON, &env, "session-token", None).expect("on");
    assert_eq!((config.http_port, config.tcp_port, config.token.as_str()), (5000, Some(5001), "session-token"));
}

#[test]
fn the_environment_forces_the_server_with_its_token_and_ports() {
    let env = env_of(&[(ENV_ENABLE, "1"), (ENV_TOKEN, "0123456789abcdef0123"), (ENV_HTTP_PORT, "0"), (ENV_TCP_PORT, "off")]);
    let off = DevApiPrefs { developer_mode: false, api_enabled: false, ..ON };
    let config = resolve(off, &env, "ignored", Some(Path::new("/data"))).expect("forced");
    assert_eq!(config.token, "0123456789abcdef0123");
    assert_eq!((config.http_port, config.tcp_port), (0, None));
    assert_eq!(config.discovery, Some(Path::new("/data").join(DISCOVERY_FILE)));
}

#[test]
fn short_or_blank_environment_values_are_ignored() {
    let env = env_of(&[(ENV_ENABLE, "0"), (ENV_TOKEN, "short"), (ENV_HTTP_PORT, "nope")]);
    assert_eq!(env, EnvOverride::default());
    assert!(env_of(&[(ENV_ENABLE, " TRUE ")]).forced);
}

#[test]
fn the_data_dir_is_the_database_folder() {
    assert_eq!(data_dir_of("/home/a/simulacra/simulacra.db"), Some(PathBuf::from("/home/a/simulacra")));
    assert_eq!(data_dir_of("simulacra.db"), None);
}

#[test]
fn generated_tokens_are_long_random_and_compared_exactly() {
    let (a, b) = (token::generate(), token::generate());
    assert_eq!(a.len(), 64);
    assert_ne!(a, b);
    assert!(token::matches(&a, &a.clone()));
    assert!(!token::matches(&a, &b) && !token::matches(&a, &a[..63]));
    assert_eq!(token::from_bearer("Bearer abc"), Some("abc"));
    assert_eq!(token::from_bearer("bearer  abc "), Some("abc"));
    assert_eq!(token::from_bearer("Basic abc"), None);
}
