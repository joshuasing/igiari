use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand};
use octocrab::Octocrab;

/// Review Renovate dependency update pull requests.
#[derive(Parser)]
#[command(name = "igiari", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List open Renovate pull requests.
    List(ScopeArgs),

    /// Step through open Renovate pull requests and approve them.
    Review(ScopeArgs),
}

/// Which pull requests to review.
#[derive(Args)]
struct ScopeArgs {
    /// Repository to include, as OWNER/NAME. Repeatable.
    #[arg(long = "repo", value_name = "OWNER/NAME")]
    repos: Vec<String>,

    /// Organisation to include. Repeatable.
    #[arg(long = "org", value_name = "ORG")]
    orgs: Vec<String>,

    /// Pull request author treated as Renovate. Repeatable.
    #[arg(long = "author", value_name = "LOGIN", default_value = "app/renovate")]
    authors: Vec<String>,
}

impl ScopeArgs {
    /// Builds a GitHub search query for open Renovate PRs in scope.
    fn search_query(&self) -> Result<String> {
        if self.repos.is_empty() && self.orgs.is_empty() {
            bail!("no scope given: pass --repo OWNER/NAME or --org ORG")
        }

        let mut q = String::from("is:pr is:open archived:false");
        for author in &self.authors {
            q.push_str(&format!(" author:{author}"))
        }
        for repo in &self.repos {
            q.push_str(&format!(" repo:{repo}"))
        }
        for org in &self.orgs {
            q.push_str(&format!(" org:{org}"))
        }

        Ok(q)
    }
}

/// Finds a GitHub token: GH_TOKEN, then GITHUB_TOKEN, then `gh auth token`.
fn github_token() -> Result<String> {
    // Use GH_TOKEN or GITHUB_TOKEN environment variables if set.
    for var in ["GH_TOKEN", "GITHUB_TOKEN"] {
        if let Ok(token) = std::env::var(var)
            && !token.is_empty()
        {
            return Ok(token);
        }
    }

    // Otherwise use token from `gh auth token`
    let out = std::process::Command::new("gh")
        .args(["auth", "token"])
        .output()
        .context("running `gh auth token`")?;
    if !out.status.success() {
        bail!(
            "`gh auth token` failed: {}",
            String::from_utf8_lossy(&out.stderr).trim(),
        );
    }
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let gh = Octocrab::builder()
        .personal_token(github_token()?)
        .build()?;

    match cli.command {
        Command::List(scope) | Command::Review(scope) => {
            let query = scope.search_query()?;
            let me = gh.current().user().await?;
            println!("authenticated as {}", me.login);
            println!("query: {query}")
        }
    }
    Ok(())
}
