use std::collections::HashMap;

/// Ganti server: pilih mirror berikutnya yang belum gagal.
pub fn next_server(total: usize, current: usize, failed: &[usize]) -> Option<usize> {
    (1..=total)
        .map(|i| (current + i) % total)
        .find(|i| !failed.contains(i))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Progress {
    pub position: u64,
    pub updated_at: u64,
    pub deleted: bool,
}

/// Sinkronisasi: data terbaru menang; hapus disimpan sebagai tombstone.
pub fn merge(local: &mut HashMap<String, Progress>, remote: HashMap<String, Progress>) {
    for (key, r) in remote {
        match local.get(&key) {
            Some(l) if l.updated_at >= r.updated_at => {}
            _ => {
                local.insert(key, r);
            }
        }
    }
}

/// Ubah playlist media HLS agar menunjuk ke segmen lokal.
pub fn localize_playlist(src: &str) -> (String, Vec<String>) {
    let mut urls = Vec::new();
    let mut out = String::new();
    for line in src.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if line.starts_with('#') {
            out.push_str(line);
        } else {
            out.push_str(&format!("seg{:05}.ts", urls.len()));
            urls.push(line.to_string());
        }
        out.push('\n');
    }
    (out, urls)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failover() {
        assert_eq!(next_server(3, 2, &[0]), Some(1));
        assert_eq!(next_server(2, 0, &[0, 1]), None);
        assert_eq!(next_server(0, 0, &[]), None);
    }

    #[test]
    fn merge_terbaru_menang() {
        let p = |position, updated_at| Progress { position, updated_at, deleted: false };
        let mut l = HashMap::from([("a".to_string(), p(10, 5))]);
        merge(&mut l, HashMap::from([("a".to_string(), p(3, 4)), ("b".to_string(), p(7, 1))]));
        assert_eq!(l["a"].position, 10);
        assert_eq!(l["b"].position, 7);
    }

    #[test]
    fn playlist_lokal() {
        let (out, urls) = localize_playlist("#EXTM3U\r\n#EXTINF:6,\r\nhttps://x/1.ts\r\n");
        assert_eq!(out, "#EXTM3U\n#EXTINF:6,\nseg00000.ts\n");
        assert_eq!(urls, ["https://x/1.ts"]);
    }
}
