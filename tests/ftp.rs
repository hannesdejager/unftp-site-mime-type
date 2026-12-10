//! Exercises the MIME-TYPE command over an authenticated FTP control connection.

use libunftp::ServerBuilder;
use std::fs;
use std::io;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;
use unftp_sbe_fs::Filesystem;
use unftp_site_mime_type::MimeTypeCommandHandler;

#[tokio::test(flavor = "current_thread")]
async fn reports_mime_types_over_the_ftp_control_connection() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let uploads = root.path().join("uploads");
    fs::create_dir(&uploads)?;
    fs::write(uploads.join("quarterly results.txt"), b"%PDF-1.7\n")?;
    fs::write(uploads.join("signature-only"), b"%PDF-1.7\n")?;
    fs::write(uploads.join("meeting notes.txt"), b"plain text\n")?;
    #[cfg(unix)]
    fs::write(uploads.join(" spaces at both ends "), b"%PDF-1.7\n")?;
    fs::write(uploads.join("empty"), [])?;
    fs::write(uploads.join("unknown"), b"\0\x01\x02")?;

    let storage_root = root.path().to_owned();
    let server = ServerBuilder::new(Box::new(move || Filesystem::new(storage_root.clone()).unwrap()))
        .site_command("MIME-TYPE", MimeTypeCommandHandler)
        .build()?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let server_task = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        server.service(stream).await.unwrap();
    });

    let mut ftp = BufReader::new(TcpStream::connect(address).await?);
    assert!(read_reply(&mut ftp).await?.starts_with("220 "));
    assert!(command(&mut ftp, "SITE MIME-TYPE uploads/signature-only").await?.starts_with("530 "));
    assert!(command(&mut ftp, "HELP SITE MIME-TYPE").await?.starts_with("530 "));
    assert!(command(&mut ftp, "USER anonymous").await?.starts_with("331 "));
    assert!(command(&mut ftp, "PASS guest").await?.starts_with("230 "));
    assert!(command(&mut ftp, "CWD uploads").await?.starts_with("250 "));

    ftp.write_all(b"HELP SITE MIME-TYPE\r\n").await?;
    assert_eq!(
        read_multiline_reply(&mut ftp).await?,
        "214-SITE MIME-TYPE: Show the likely media type of a file\r\n \
         Usage: SITE MIME-TYPE <path>\r\n \
         Detects the type from the first 8 KiB of the file, then from its name.\r\n \
         Replies application/octet-stream if neither identifies it.\r\n\
         214 End\r\n"
    );

    assert_eq!(command(&mut ftp, "site mime-type quarterly results.txt").await?, "200 application/pdf\r\n");
    assert_eq!(command(&mut ftp, "SITE MIME-TYPE /uploads/signature-only").await?, "200 application/pdf\r\n");
    assert_eq!(command(&mut ftp, "SITE MIME-TYPE meeting notes.txt").await?, "200 text/plain\r\n");
    #[cfg(unix)]
    assert_eq!(command(&mut ftp, "SITE MIME-TYPE  spaces at both ends ").await?, "200 application/pdf\r\n");
    assert_eq!(command(&mut ftp, "SITE MIME-TYPE unknown").await?, "200 application/octet-stream\r\n");
    assert_eq!(command(&mut ftp, "SITE MIME-TYPE empty").await?, "200 application/octet-stream\r\n");

    assert!(command(&mut ftp, "SITE MIME-TYPE").await?.starts_with("501 "));
    assert!(command(&mut ftp, "SITE MIME-TYPE bad\0name").await?.starts_with("501 "));
    assert!(command(&mut ftp, "SITE MIME-TYPE missing.txt").await?.starts_with("550 "));
    assert!(command(&mut ftp, "SITE MIME-TYPE /uploads").await?.starts_with("550 "));
    assert!(command(&mut ftp, "QUIT").await?.starts_with("221 "));

    drop(ftp);
    timeout(Duration::from_secs(5), server_task).await??;
    Ok(())
}

async fn command(ftp: &mut BufReader<TcpStream>, command: &str) -> io::Result<String> {
    ftp.write_all(format!("{command}\r\n").as_bytes()).await?;
    read_reply(ftp).await
}

/// Reads lines until the one that ends a multiline reply, such as `214 End`.
async fn read_multiline_reply(ftp: &mut BufReader<TcpStream>) -> io::Result<String> {
    let mut reply = String::new();
    loop {
        let line = read_reply(ftp).await?;
        let last = line.as_bytes().get(3) == Some(&b' ') && line.as_bytes()[..3].iter().all(u8::is_ascii_digit);
        reply.push_str(&line);
        if last {
            return Ok(reply);
        }
    }
}

async fn read_reply(ftp: &mut BufReader<TcpStream>) -> io::Result<String> {
    let mut reply = String::new();
    if timeout(Duration::from_secs(5), ftp.read_line(&mut reply)).await?? == 0 {
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "FTP control connection closed"));
    }
    Ok(reply)
}
