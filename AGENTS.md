# AGENTS.md

## Add the command to a libunftp app

- Add `unftp-site-mime-type` as a dependency and use libunftp 0.27.0 as shown in README.md so the server and extension share the published unftp-core types. Choose the TLS provider on the app's libunftp dependency.
- Import `unftp_site_mime_type::MimeTypeCommandHandler` and add `.site_command("MIME-TYPE", MimeTypeCommandHandler)` to the existing `ServerBuilder` before `.build()`. If the app calls `.user_detail_provider(...)`, register the command after that call.
- Verify over an authenticated FTP connection with `SITE MIME-TYPE <path>`. The handler resolves relative paths against the session's working directory. See [README.md](README.md) for the server example and reply codes.

## Git Commit messages

- No conventional commits please
- Separate subject from body with a blank line
- Limit the subject line to roughly 50 characters
- Capitalize the subject line
- Do not end the subject line with a period
- Use the imperative mood in the subject line
- Wrap the body at 72 characters
- Use the body to explain what and why and context vs. how
- Write thoughtful commit messages like David Tolnay
- Write for the next person reading git log: A good commit title should let you scan history quickly without needing to run git show for every minor bump
