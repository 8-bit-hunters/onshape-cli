use crate::client::OnshapeClient;

mod client;
mod models;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let access_key = std::env::var("ONSHAPE_ACCESS_KEY")?;
    let secret_key = std::env::var("ONSHAPE_SECRET_KEY")?;

    let client = OnshapeClient::builder()
        .access_key(access_key)
        .secret_key(secret_key)
        .base_url("https://cad.onshape.com")?
        .build()?;

    let document_id = "c8af47d5c414c74f45aff6c6";

    let workspaces = client.get_document_workspaces(document_id).await?;

    println!("{:#?}", workspaces);

    Ok(())
}
