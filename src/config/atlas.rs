use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Atlas {
    #[env("ATLAS_TRUST_LOCAL_PROXY", default = false)]
    pub trust_local_proxy: bool,
    #[env("ATLAS_LOCAL_METRICS", default = false)]
    pub local_metrics: bool,
    #[env("ATLAS_LOCAL_MCP", default = false)]
    pub local_mcp: bool,
    #[env("ATLAS_MCP_OAUTH_ISSUER", default = "")]
    pub mcp_oauth_issuer: String,
    #[env("ATLAS_MCP_INTROSPECTION_URL", default = "")]
    pub mcp_introspection_url: String,
    #[env("ATLAS_MCP_INTROSPECTION_SECRET", default = "")]
    pub mcp_introspection_secret: String,
    #[env("ATLAS_JOIN_LOCAL_QUOTA", default = false)]
    pub join_local_quota: bool,
}
