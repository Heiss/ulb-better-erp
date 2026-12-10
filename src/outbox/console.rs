//! Operator commands for the outbox; the same over REST and MCP with the
//! key `core.outbox.manage` (`commands.rs`, #152).

use laravel::console::{Console, command};

use super::{BATCH, deliver_due, failed, retry};

/// Deliver the due outbox entries now, as the scheduled job does.
#[command("outbox:run")]
pub async fn outbox_run(console: &mut Console) -> laravel::Result<u8> {
    let report = deliver_due(BATCH).await?;
    console.info(format!(
        "Outbox: {} delivered, {} waiting for a retry, {} failed.",
        report.done, report.retrying, report.failed
    ));
    Ok(u8::from(report.failed > 0))
}

/// List the failed outbox entries, newest first.
#[command("outbox:failed")]
pub async fn outbox_failed(console: &mut Console) -> laravel::Result<u8> {
    let entries = failed().await?;
    if entries.is_empty() {
        console.info("No failed outbox entries.");
        return Ok(0);
    }
    for entry in &entries {
        console.line(format!(
            "{} {} {} after {} attempts: {}",
            entry.id,
            entry.kind,
            entry.dedupe_key,
            entry.attempts,
            entry.last_error.as_deref().unwrap_or("-")
        ));
    }
    console.warn(format!("{} failed outbox entries.", entries.len()));
    Ok(1)
}

/// Retry a failed outbox entry with the full schedule.
#[command("outbox:retry")]
pub async fn outbox_retry(
    /// The entry's ID.
    id: u64,
    console: &mut Console,
) -> laravel::Result<u8> {
    match retry(id).await? {
        Ok(()) => {
            console.success(format!("Outbox entry {id} is pending again."));
            Ok(0)
        }
        Err(problem) => {
            console.error(problem);
            Ok(1)
        }
    }
}
