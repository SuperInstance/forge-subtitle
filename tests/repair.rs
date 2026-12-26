use forge_subtitle::{SubtitleDecomposer as S, SubtitleTile};

fn key(t: &[SubtitleTile]) -> Vec<(u64, u64, String)> {
    t.iter()
        .map(|t| (t.start_ms, t.end_ms, t.text.clone()))
        .collect()
}

#[test]
fn line_endings_and_bom_do_not_matter() {
    let mut seed = 11u64;
    let mut next = move |n: u64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 33) % n
    };
    for _ in 0..200 {
        let mut want = Vec::new();
        let (mut srt, mut vtt) = (String::new(), String::from("WEBVTT\n\n"));
        let at = |ms: u64, sep: char| {
            format!(
                "{:02}:{:02}:{:02}{sep}{:03}",
                ms / 3_600_000,
                ms / 60_000 % 60,
                ms / 1000 % 60,
                ms % 1000
            )
        };
        for i in 0..1 + next(5) {
            let a = next(40_000_000);
            let b = a + next(9000);
            let text = ["x", "y z", "two\nlines", "é"][next(4) as usize];
            want.push((a, b, text.to_string()));
            srt += &format!("{}\n{} --> {}\n{text}\n\n", i + 1, at(a, ','), at(b, ','));
            vtt += &format!("{} --> {} align:start\n{text}\n\n", at(a, '.'), at(b, '.'));
        }
        for (end, bom) in [("\n", ""), ("\r\n", ""), ("\r\n", "\u{feff}"), ("\r", "")] {
            let s = format!("{bom}{}", srt.replace('\n', end));
            let v = format!("{bom}{}", vtt.replace('\n', end));
            assert_eq!(key(&S::parse_srt(&s)), want, "{s:?}");
            assert_eq!(key(&S::parse_vtt(&v)), want, "{v:?}");
        }
    }
}

#[test]
fn bad_timestamps_are_rejected_not_zeroed() {
    for ts in [
        "xx --> yy",
        "00:00:01,000 --> nope",
        "00:00:02,000 --> 00:00:01,000",
        "00:99:00,000 --> 01:00:00,000",
        "99999999999999999999:00:00,000 --> 00:00:01,000",
        "9999999999999999:00:00,000 --> 9999999999999999:00:01,000",
    ] {
        assert!(S::parse_srt(&format!("1\n{ts}\nhi")).is_empty(), "{ts}");
    }
}

#[test]
fn extreme_times_do_not_panic() {
    let mut t = S::parse_srt("1\n00:00:05,000 --> 00:00:06,000\nhello there friend")[0].clone();
    for offset in [i64::MIN, i64::MAX] {
        S::shift_timing(std::slice::from_ref(&t), offset);
    }
    t.end_ms = 0;
    assert!(!S::split_long(&t, 5).is_empty());
    S::duration_seconds(std::slice::from_ref(&t));
    S::merge_tiles(&[t.clone(), t], u64::MAX);
}

#[test]
fn written_files_read_back() {
    let vtt = "WEBVTT\n\nintro\n00:00:01.000 --> 00:00:02.500 align:start\nhi";
    let again = S::to_vtt(&S::parse_vtt(vtt));
    assert_eq!(again, vtt);
    let mut t = S::parse_vtt(vtt);
    t[0].text = "a\n\nb".into();
    assert_eq!(S::parse_srt(&S::to_srt(&t))[0].text, "a\nb");
}
