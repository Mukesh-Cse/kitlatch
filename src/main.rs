use std::{env, error::Error, net::Ipv4Addr, num::NonZeroU16};

use tokio::net::TcpListener;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let port = match env::var("KITLATCH_PORT") {
        Ok(value) => value
            .parse::<NonZeroU16>()
            .map_err(|_| "KITLATCH_PORT must be 1 through 65535")?
            .get(),
        Err(env::VarError::NotPresent) => 3100,
        Err(err) => return Err(err.into()),
    };

    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
    eprintln!(
        "KitLatch local assessment API on http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, kitlatch::http::router())
        .with_graceful_shutdown(async {
            if let Err(err) = tokio::signal::ctrl_c().await {
                eprintln!("Unable to receive shutdown signal: {err}");
            }
        })
        .await?;
    Ok(())
}
