# unftp-site-mime-type

[![Crate Version](https://img.shields.io/crates/v/unftp-site-mime-type.svg)](https://crates.io/crates/unftp-site-mime-type)
[![API Docs](https://docs.rs/unftp-site-mime-type/badge.svg)](https://docs.rs/unftp-site-mime-type)
[![Build Status](https://github.com/hannesdejager/unftp-site-mime-type/actions/workflows/ci.yml/badge.svg)](https://github.com/hannesdejager/unftp-site-mime-type/actions/workflows/ci.yml)
[![Crate License](https://img.shields.io/crates/l/unftp-site-mime-type.svg)](https://crates.io/crates/unftp-site-mime-type)
[![Downloads](https://img.shields.io/crates/d/unftp-site-mime-type.svg?logo=rust)](https://crates.io/crates/unftp-site-mime-type)
[![Ko-fi](https://img.shields.io/badge/donate-ko--fi-red)](https://ko-fi.com/hannesdejager)

`unftp-site-mime-type` adds a read-only `SITE MIME-TYPE` command to
[libunftp](https://github.com/Cloudinvoke/libunftp). An authenticated FTP client can
ask for the likely MIME type of an existing file and receive a single reply on
the control connection.

```text
> SITE MIME-TYPE reports/quarterly results.pdf
< 200 application/pdf
```

## Register the command

This extension uses the published `unftp-core` 0.1.2 API. To add it to an existing server,
register `MimeTypeCommandHandler` on the builder. If you use
`ServerBuilder::user_detail_provider`, call it before registering SITE
commands.

Add the following dependencies to your application.
Use libunftp 0.27.0, which shares the published core API with this extension.

```toml
[dependencies]
libunftp = "0.27.0"
unftp-sbe-fs = "0.4.2"
unftp-site-mime-type = "0.1.0"
tokio = { version = "1", features = ["macros", "rt"] }
```

This example serves the current directory on localhost using libunftp's
anonymous authenticator. Run it from a directory with a sample PDF.

```no_run
use libunftp::ServerBuilder;
use unftp_sbe_fs::Filesystem;
use unftp_site_mime_type::MimeTypeCommandHandler;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::current_dir()?;
    let server = ServerBuilder::new(Box::new(move || Filesystem::new(root.clone()).unwrap()))
        .site_command("MIME-TYPE", MimeTypeCommandHandler)
        .build()?;

    server.listen("127.0.0.1:2121").await?;
    Ok(())
}
```

Log in as `anonymous` and send `SITE MIME-TYPE sample.pdf`. For example,
with curl's FTP quote option. The example also lists the directory.

```sh
curl --user anonymous:guest --quote 'SITE MIME-TYPE sample.pdf' --verbose ftp://127.0.0.1:2121/
```

## Path and detection rules

The text after `SITE MIME-TYPE ` is a single FTP pathname. Send spaces
literally, including any that are part of the filename. Relative paths are
resolved from the session's current directory. Absolute paths refer to the
backend's FTP namespace. The handler uses the session's storage backend and
authenticated user for both the metadata check and the read. The backend must
report the path as a regular file.

The handler reads up to 8 KiB asynchronously from the start of the file. It
returns one media type, using the first applicable rule in this order.

1. A signature recognized by [infer](https://docs.rs/infer/0.22).
2. A filename extension recognized by [mime_guess](https://docs.rs/mime_guess/2).
3. `application/octet-stream` if neither yields a type.

A file whose first bytes identify it as a PDF will return `application/pdf`
even if it has a `.txt` extension. Formats with similar headers may be reported
as their container type. The result is an estimate suitable for display or
client-side hints.

## FTP replies

`MIME-TYPE` is a site-specific extension under
[RFC 959 §4.1.3](https://www.rfc-editor.org/rfc/rfc959.html#section-4.1.3).

| Code | Meaning |
| --- | --- |
| `200` | Success. The reply text is a single media type such as `application/pdf`. |
| `450` | The backend reported that the file is temporarily unavailable. |
| `451` | The backend could not inspect the file or the read failed. |
| `501` | The pathname is missing or contains a NUL byte. |
| `502` | The backend does not implement a required storage operation. |
| `530` | The session has not logged in. |
| `550` | The file is missing, access was denied, or the path is not a regular file. |
| `553` | The backend rejected the pathname. |

After logging in, clients can send `HELP SITE MIME-TYPE` for the usage and a short
description of the detection rules.

## TLS provider

Choose the TLS provider on the application's `libunftp` dependency. The handler
uses the shared SITE API in `unftp-core`.

## License

[Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0).
