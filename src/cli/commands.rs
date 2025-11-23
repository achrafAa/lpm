use clap::Args;

#[derive(Args)]
pub struct InstallArgs {
    pub package: String,
}

#[derive(Args)]
pub struct RemoveArgs {
    pub package: String,
}

#[derive(Args)]
pub struct ReinstallArgs {
    pub package: String,
}

#[derive(Args)]
pub struct SearchArgs {
    pub query: String,
}

