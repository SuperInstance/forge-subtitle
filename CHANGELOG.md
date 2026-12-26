# Changelog

## 0.2.0

- CRLF, CR and a byte order mark are handled. A CRLF SRT file no longer becomes one cue.
- Timestamps are checked; a bad one rejects the cue instead of reading as 0. VTT cue settings no longer change the end time.
- `try_parse_srt` and `try_parse_vtt` report the bad block.
- VTT cue identifiers and settings survive a round trip.
- Text lengths are counted in characters, and extreme times no longer panic.
