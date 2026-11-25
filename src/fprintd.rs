// SPDX-License-Identifier: GPL-3.0-only

//! Fingerprint verification through fprintd's D-Bus API.
//!
//! Runs next to the PAM password conversation on the lock screen, so the user
//! can either type their password or touch the reader at any time.

use futures_util::StreamExt;
use std::time::Duration;
use zbus::Connection;
use zbus::OwnedObjectPath;
use zbus::proxy;

#[proxy(
    interface = "net.reactivated.Fprint.Manager",
    default_service = "net.reactivated.Fprint",
    default_path = "/net/reactivated/Fprint/Manager"
)]
trait Manager {
    async fn get_default_device(&self) -> zbus::Result<OwnedObjectPath>;
}

#[proxy(
    interface = "net.reactivated.Fprint.Device",
    default_service = "net.reactivated.Fprint"
)]
trait Device {
    async fn list_enrolled_fingers(&self, username: &str) -> zbus::Result<Vec<String>>;
    async fn claim(&self, username: &str) -> zbus::Result<()>;
    async fn release(&self) -> zbus::Result<()>;
    async fn verify_start(&self, finger_name: &str) -> zbus::Result<()>;
    async fn verify_stop(&self) -> zbus::Result<()>;

    #[zbus(signal)]
    fn verify_status(&self, result: &str, done: bool) -> zbus::Result<()>;
}

enum Outcome {
    /// A finger matched.
    Matched,
    /// The device went away or reported an error; try again later.
    Retry(zbus::Error),
}

/// Waits until one of `username`'s enrolled fingers matches.
///
/// Returns `None` when fingerprint unlock is unavailable (no fprintd, no
/// reader or no enrolled fingers), so the caller can stop trying.
pub async fn wait_for_match(username: &str) -> Option<()> {
    loop {
        let conn = match Connection::system().await {
            Ok(conn) => conn,
            Err(err) => {
                tracing::info!("fingerprint unavailable: no system bus: {err}");
                return None;
            }
        };
        let device = match device(&conn, username).await {
            Ok(device) => device,
            Err(err) => {
                tracing::info!("fingerprint unavailable: {err}");
                return None;
            }
        };

        match verify(&device, username).await {
            Outcome::Matched => return Some(()),
            Outcome::Retry(err) => {
                tracing::warn!("fingerprint verification failed, retrying: {err}");
                // Leave time for the reader to come back, e.g. after resume.
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
        }
    }
}

/// Default reader, if the user has fingers enrolled on it.
async fn device<'a>(conn: &Connection, username: &str) -> zbus::Result<DeviceProxy<'a>> {
    let path = ManagerProxy::new(conn).await?.get_default_device().await?;
    let device = DeviceProxy::builder(conn).path(path).build().await?;
    if device.list_enrolled_fingers(username).await?.is_empty() {
        return Err(zbus::Error::Failure("no enrolled fingers".into()));
    }
    Ok(device)
}

async fn verify(device: &DeviceProxy<'_>, username: &str) -> Outcome {
    if let Err(err) = device.claim(username).await {
        return Outcome::Retry(err);
    }
    let outcome = verify_claimed(device).await;
    // fprintd also releases the device when our bus connection closes.
    if let Err(err) = device.release().await {
        tracing::debug!("failed to release fingerprint reader: {err}");
    }
    outcome
}

async fn verify_claimed(device: &DeviceProxy<'_>) -> Outcome {
    let mut statuses = match device.receive_verify_status().await {
        Ok(statuses) => statuses,
        Err(err) => return Outcome::Retry(err),
    };

    loop {
        if let Err(err) = device.verify_start("any").await {
            return Outcome::Retry(err);
        }

        let result = loop {
            let Some(status) = statuses.next().await else {
                return Outcome::Retry(zbus::Error::Failure("signal stream ended".into()));
            };
            let args = match status.args() {
                Ok(args) => args,
                Err(err) => return Outcome::Retry(err),
            };
            tracing::info!("fingerprint status: {} (done: {})", args.result, args.done);
            // `verify-retry-*` results (finger moved too fast, etc.) are not
            // final: the reader keeps scanning.
            if args.done {
                break args.result.to_string();
            }
        };

        if let Err(err) = device.verify_stop().await {
            tracing::debug!("failed to stop fingerprint verification: {err}");
        }

        match result.as_str() {
            "verify-match" => return Outcome::Matched,
            // Wrong finger: scan again.
            "verify-no-match" => continue,
            other => {
                return Outcome::Retry(zbus::Error::Failure(format!(
                    "verification ended with {other}"
                )));
            }
        }
    }
}
