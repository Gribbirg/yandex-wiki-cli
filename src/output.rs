use crate::error::AppError;
use std::io::Write;

pub(crate) fn write(
    mut writer: impl Write,
    value: &serde_json::Value,
    compact: bool,
) -> Result<(), AppError> {
    if compact {
        serde_json::to_writer(&mut writer, value)?
    } else {
        serde_json::to_writer_pretty(&mut writer, value)?
    }
    writeln!(writer)?;
    writer.flush()?;
    Ok(())
}
