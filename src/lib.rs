#![doc = include_str!("../README.md")]

use async_trait::async_trait;
use tokio::io::AsyncReadExt;
use unftp_core::auth::UserDetail;
use unftp_core::controlchan::{Reply, ReplyCode};
use unftp_core::site::{SiteCommandContext, SiteCommandHandler, SiteCommandHelp};
use unftp_core::storage::{ErrorKind, Metadata, StorageBackend};

const SAMPLE_SIZE: u64 = 8 * 1024;

/// Reports the likely MIME type of a regular file in response to `SITE MIME-TYPE`.
///
/// Register this handler with [`ServerBuilder::site_command`](https://docs.rs/libunftp/latest/libunftp/struct.ServerBuilder.html#method.site_command)
/// under the name `"MIME-TYPE"`.
#[derive(Debug, Default, Clone, Copy)]
pub struct MimeTypeCommandHandler;

#[async_trait]
impl<Storage, User> SiteCommandHandler<Storage, User> for MimeTypeCommandHandler
where
    Storage: StorageBackend<User> + 'static,
    Storage::Metadata: Metadata,
    User: UserDetail + 'static,
{
    async fn handle(&self, context: &SiteCommandContext<Storage, User>) -> Reply {
        if context.arguments().is_empty() || context.arguments().contains('\0') {
            return Reply::new(ReplyCode::ParameterSyntaxError, "Usage: SITE MIME-TYPE <path>");
        }

        let Some(user) = context.user() else {
            return Reply::new(ReplyCode::NotLoggedIn, "Login required");
        };

        let path = context.cwd().join(context.arguments());
        match context.storage().metadata(user, &path).await {
            Ok(metadata) if metadata.is_file() => {}
            Ok(_) => return Reply::new(ReplyCode::FileError, "Not a regular file"),
            Err(error) => return storage_error_reply(error.kind()),
        }

        let reader = match context.storage().get(user, &path, 0).await {
            Ok(reader) => reader,
            Err(error) => return storage_error_reply(error.kind()),
        };
        let mut sample = Vec::new();
        if reader.take(SAMPLE_SIZE).read_to_end(&mut sample).await.is_err() {
            return Reply::new(ReplyCode::LocalError, "Could not read file contents");
        }

        let media_type = infer::get(&sample)
            .map(|kind| kind.mime_type())
            .or_else(|| mime_guess::from_path(&path).first_raw())
            .unwrap_or("application/octet-stream");
        Reply::new(ReplyCode::CommandOkay, media_type)
    }

    /// Describes `SITE MIME-TYPE` for `HELP SITE`.
    fn help(&self) -> SiteCommandHelp {
        SiteCommandHelp::new("Show the likely media type of a file")
            .with_usage("<path>")
            .with_description(format!(
                "Detects the type from the first {} KiB of the file, then from its name.\n\
                 Replies application/octet-stream if neither identifies it.",
                SAMPLE_SIZE / 1024
            ))
    }
}

fn storage_error_reply(kind: ErrorKind) -> Reply {
    match kind {
        ErrorKind::TransientFileNotAvailable => Reply::new(ReplyCode::TransientFileError, "File temporarily unavailable"),
        ErrorKind::PermanentFileNotAvailable | ErrorKind::PermanentDirectoryNotAvailable | ErrorKind::PermissionDenied => {
            Reply::new(ReplyCode::FileError, "File unavailable")
        }
        ErrorKind::FileNameNotAllowedError => Reply::new(ReplyCode::BadFileName, "File name not allowed"),
        ErrorKind::CommandNotImplemented => Reply::new(ReplyCode::CommandNotImplemented, "Storage backend does not support this operation"),
        _ => Reply::new(ReplyCode::LocalError, "Could not inspect file"),
    }
}
