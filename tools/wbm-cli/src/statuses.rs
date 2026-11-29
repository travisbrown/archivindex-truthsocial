//! CSV export of complete statuses in compact snapshots.

use std::io::Write;
use std::path::Path;

use archivindex_truthsocial::model::{ResponseBody, Status};
use archivindex_wbm::digest::Sha1Digest;
use archivindex_wbm_json_processing::io::read::SnapshotReader;

use super::Error;

/// Stream one CSV row per status occurrence, preserving the containing snapshot's digest.
pub fn write(path: &Path, output: impl Write) -> Result<(), Error> {
    let reader = SnapshotReader::open(path)?;
    let mut writer = csv::Writer::from_writer(output);
    writer.write_record(["digest", "user_id", "screen_name", "status_id"])?;

    for snapshot in reader {
        let snapshot = snapshot?;
        match serde_json::from_str::<ResponseBody<'_>>(snapshot.content.as_str()) {
            Ok(ResponseBody::Statuses(content)) => {
                for status in content.statuses() {
                    write_status(&mut writer, snapshot.digest, status)?;
                }
            }
            Ok(ResponseBody::Account(_)) => {}
            Err(error) => tracing::warn!(
                "Snapshot {} holds neither statuses nor an account: {error}",
                snapshot.digest
            ),
        }
    }

    writer.flush()?;

    Ok(())
}

/// Visit the status before its embedded quote, reply, and reblog, including their descendants.
fn write_status<W: Write>(
    writer: &mut csv::Writer<W>,
    digest: Sha1Digest,
    status: &Status<'_>,
) -> Result<(), Error> {
    writer.serialize((
        digest.to_string(),
        status.account.id,
        &status.account.username,
        status.id,
    ))?;

    for nested in [&status.quote, &status.in_reply_to, &status.reblog]
        .into_iter()
        .flatten()
    {
        write_status(writer, digest, nested)?;
    }

    Ok(())
}
