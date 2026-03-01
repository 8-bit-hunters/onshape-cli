use onshape_api::auth::Key;
use onshape_api::client::OnshapeClient;
use onshape_api::rest_api::variables::Variables;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let access_key = Key::new(std::env::var("ONSHAPE_ACCESS_KEY")?.into_bytes());
    let secret_key = Key::new(std::env::var("ONSHAPE_SECRET_KEY")?.into_bytes());

    let client = OnshapeClient::builder()
        .access_key(access_key)
        .secret_key(secret_key)
        .base_url("https://cad.onshape.com")?
        .build()?;

    let did = "c8af47d5c414c74f45aff6c6";
    let wid = "b3d4eafc98ed80272a5138ad";
    let eid = "22288073c82884ebc2d8e151";
    let tables = client.get_variables(did, wid, eid).await?;

    for table in tables {
        for var in table.variables {
            println!("{:#?}", var);
        }
    }

    Ok(())
}
