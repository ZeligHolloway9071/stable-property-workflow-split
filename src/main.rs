mod infrai_client;
mod property_assignment;

use std::env;

use infrai_client::InfraiClient;
use property_assignment::assign_property_work;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let user_id = env::args()
        .nth(1)
        .ok_or("usage: cargo run -- <user_id> <flag_key>")?;
    let flag_key = env::args()
        .nth(2)
        .filter(|key| !key.trim().is_empty())
        .ok_or("usage: cargo run -- <user_id> <flag_key>")?;
    let client = InfraiClient::from_env()?;
    let assignment = assign_property_work(&client, &user_id, &flag_key).await?;

    println!("user={} email={}", assignment.user_id, assignment.email);
    println!("bucket={}", assignment.bucket);
    println!("maintenance={}", assignment.work.maintenance_request);
    println!("document={}", assignment.work.tenant_document);
    println!("inspection={}", assignment.work.inspection_reminder);
    Ok(())
}
