use laravel::console::{Console, command};

use crate::models::Chirp;

/// Delete all chirps from the database
#[command("chirps:delete-all")]
pub async fn delete_all_chirps(console: &mut Console) -> laravel::Result<()> {
    let count = Chirp::query().count().await?;
    Chirp::query().truncate().await?;

    console.success(format!("Successfully deleted {count} chirps."));

    Ok(())
}
