//! Console command of the gateway; the same as `mail_gateway.poll` over
//! REST and MCP.

use laravel::console::{Console, command};

use super::poll;

/// Read every function mailbox now, as the job does each minute.
#[command("mail_gateway:poll")]
pub async fn mail_gateway_poll(console: &mut Console) -> laravel::Result<u8> {
    let report = poll().await?;
    if let Some(reason) = &report.skipped {
        console.warn(format!("Mail gateway: nothing read, {reason}."));
        return Ok(0);
    }
    console.info(format!(
        "Mail gateway: {} mailboxes, {} new, {} known, {} refused, {} postponed.",
        report.mailboxes, report.new, report.known, report.refused, report.later
    ));
    for error in &report.errors {
        console.error(error);
    }
    Ok(u8::from(!report.errors.is_empty()))
}
