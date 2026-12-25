//! Environment scrubbing so child processes receive zero ambient secrets.

use std::collections::BTreeMap;

const BLOCKED_EXACT: &[&str] = &[
    "SSH_AUTH_SOCK",
    "AWS_ACCESS_KEY_ID",
    "AWS_SECRET_ACCESS_KEY",
    "AWS_SESSION_TOKEN",
    "OPENAI_API_KEY",
    "ANTHROPIC_API_KEY",
    "GH_TOKEN",
    "GITHUB_TOKEN",
    "GOOGLE_API_KEY",
    "GEMINI_API_KEY",
    "OPENROUTER_API_KEY",
    "HUGGING_FACE_HUB_TOKEN",
    "HF_TOKEN",
    "NPM_TOKEN",
    "CARGO_REGISTRY_TOKEN",
    "PYPI_API_TOKEN",
    "DOCKER_AUTH_CONFIG",
    "KUBECONFIG",
    "LD_PRELOAD",
    "LD_LIBRARY_PATH",
    "LD_AUDIT",
    "DYLD_INSERT_LIBRARIES",
    "DYLD_LIBRARY_PATH",
    "DYLD_FRAMEWORK_PATH",
    "BASH_ENV",
    "ENV",
    "PROMPT_COMMAND",
    "GIT_SSH_COMMAND",
    "GIT_ASKPASS",
    "SSH_ASKPASS",
    "NODE_OPTIONS",
    "PYTHONSTARTUP",
    "RUBYOPT",
    "PERL5OPT",
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "CARGO_BUILD_RUSTC_WRAPPER",
    "DATABASE_URL",
    "GOOGLE_APPLICATION_CREDENTIALS",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
    "GIT_EXEC_PATH",
    "GIT_TEMPLATE_DIR",
    "GIT_PROXY_COMMAND",
    "GIT_EXTERNAL_DIFF",
    "GIT_PAGER",
    "PYTHONPATH",
    "PYTHONHOME",
    "PERL5LIB",
    "PERLLIB",
    "RUBYLIB",
    "NODE_PATH",
    "CLASSPATH",
    "ZDOTDIR",
    "IFS",
    "BASHOPTS",
    "SHELLOPTS",
    "PS4",
    "CDPATH",
    "FPATH",
    "PERL5DB",
    "PERL5DB_CMD",
    "PYTHONINSPECT",
    "PYTHONUSERBASE",
    "JAVA_TOOL_OPTIONS",
    "_JAVA_OPTIONS",
    "JDK_JAVA_OPTIONS",
    "GCONV_PATH",
    "GETCONF_DIR",
    "HOSTALIASES",
    "GLIBC_TUNABLES",
    "MALLOC_INSERT_LIBRARIES",
    "GIT_SSH",
    "GIT_CREDENTIAL_HELPER",
    "GIT_HTTP_EXTRAHEADER",
    "GIT_SSL_NO_VERIFY",
    "NETRC",
    "PGPASSFILE",
    "MYSQL_PWD",
    "COR_ENABLE_PROFILING",
    "COR_PROFILER",
    "COR_PROFILER_PATH",
    "CORECLR_ENABLE_PROFILING",
    "CORECLR_PROFILER",
    "CORECLR_PROFILER_PATH",
    "DOTNET_STARTUP_HOOKS",
    "DOTNET_ADDITIONAL_DEPS",
    "PATHEXT",
    "COMSPEC",
];

const BLOCKED_SUFFIXES: &[&str] = &[
    "_API_KEY",
    "_APIKEY",
    "_TOKEN",
    "_TOKENS",
    "_SECRET",
    "_SECRETS",
    "_SECRET_KEY",
    "_ACCESS_KEY",
    "_SIGNING_KEY",
    "_ENCRYPTION_KEY",
    "_PASSWORD",
    "_PASSWORDS",
    "_PASSWD",
    "_CREDENTIAL",
    "_CREDENTIALS",
    "_PRIVATE_KEY",
    "_PRIVATEKEY",
    "_COOKIE",
    "_DSN",
    "_AUTH",
    "_BEARER",
];

const BLOCKED_PREFIXES: &[&str] = &[
    "AZURE_",
    "AWS_",
    "SSH_",
    "GCP_",
    "CLOUDSDK_",
    "LD_",
    "DYLD_",
    "BASH_FUNC_",
    "GIT_CONFIG_",
    "SRX_RECONNECT_",
    "SRX_MASTER_KEY",
];

/// Returns `true` when `key` matches a blocked secret, loader, or invalid variable name.
pub fn is_blocked_env_key(key: &str) -> bool {
    if key.is_empty()
        || key.len() > 256
        || key.contains('=')
        || key
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || crate::is_bidi_or_invisible(c))
    {
        return true;
    }
    let upper = key.to_ascii_uppercase();
    if BLOCKED_EXACT.contains(&upper.as_str()) {
        return true;
    }
    if BLOCKED_PREFIXES.iter().any(|p| upper.starts_with(p)) {
        return true;
    }
    if BLOCKED_SUFFIXES.iter().any(|s| upper.ends_with(s)) {
        return true;
    }
    false
}

/// Filters an explicit child environment map and drops all secret keys and NUL values.
///
/// Never reads ambient environment variables from the host process.
pub fn scrub_child_env(explicit: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    explicit
        .iter()
        .filter(|(k, v)| !is_blocked_env_key(k) && !v.contains('\0'))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}
