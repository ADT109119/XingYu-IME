use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Debug, Clone)]
struct LexiconEntry {
    key: Cow<'static, str>,
    candidate: Cow<'static, str>,
    score: f64,
}

#[derive(Debug, Clone, Copy)]
struct MinHeapItem {
    score: f64,
    idx: usize,
}

impl PartialEq for MinHeapItem {
    fn eq(&self, other: &Self) -> bool {
        self.score.to_bits() == other.score.to_bits() && self.idx == other.idx
    }
}

impl Eq for MinHeapItem {}

impl PartialOrd for MinHeapItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for MinHeapItem {
    fn cmp(&self, other: &Self) -> Ordering {
        // Min-heap by score (smallest score pops first so we keep top-K highest scores).
        other
            .score
            .total_cmp(&self.score)
            .then_with(|| self.idx.cmp(&other.idx))
    }
}

/// 緊湊型排序前綴詞庫索引（取代高記憶體開銷的 HashMap 節點樹）
///
/// - 內建詞庫透過 `from_static_entries` 直接借用 `&'static str`，避免 25 萬筆詞條的逐筆 heap String 配置。
/// - 支援 O(log N) 精確查詞（`find_exact`）與前綴範圍定位（`find_prefix` / `has_prefix`）。
/// - `find_prefix` 以固定大小 min-heap 僅在最後複製勝出的前 `limit` 筆字串，避免整棵子樹全量複製與排序。
#[derive(Default, Debug, Clone)]
pub struct PrefixTrie {
    entries: Vec<LexiconEntry>,
}

impl PrefixTrie {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// 批次從靜態字串切片建置詞庫索引（供內建 `include_str!` 詞庫使用，零逐筆 String 配置）
    pub fn from_static_entries(raw_entries: Vec<(&'static str, &'static str, f64)>) -> Self {
        let mut entries: Vec<LexiconEntry> = raw_entries
            .into_iter()
            .map(|(key, candidate, score)| LexiconEntry {
                key: Cow::Borrowed(key),
                candidate: Cow::Borrowed(candidate),
                score,
            })
            .collect();

        // 單次依最終查詢順序 (key ASC, score DESC, candidate ASC) 排序
        entries.sort_unstable_by(|a, b| {
            a.key
                .as_ref()
                .cmp(b.key.as_ref())
                .then_with(|| b.score.total_cmp(&a.score))
                .then_with(|| a.candidate.as_ref().cmp(b.candidate.as_ref()))
        });

        // 原地對每個 key 區間去重：因區間內已按分數由高到低排序，首次出現即為最高分
        let len = entries.len();
        let mut write = 0usize;
        let mut read = 0usize;
        while read < len {
            let group_key_end = {
                let mut e = read + 1;
                while e < len && entries[e].key == entries[read].key {
                    e += 1;
                }
                e
            };

            if group_key_end - read == 1 {
                if write != read {
                    entries.swap(write, read);
                }
                write += 1;
            } else {
                let group_write_start = write;
                for i in read..group_key_end {
                    let is_dup = (group_write_start..write)
                        .any(|w| entries[w].candidate == entries[i].candidate);
                    if !is_dup {
                        if write != i {
                            entries.swap(write, i);
                        }
                        write += 1;
                    }
                }
            }

            read = group_key_end;
        }
        entries.truncate(write);
        entries.shrink_to_fit();

        Self { entries }
    }

    /// 詞條總數
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 是否為空詞庫
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 動態插入單一項目（供自訂辭典與測試使用）
    pub fn insert(&mut self, key: &str, candidate: String, score: f64) {
        let lo = self.entries.partition_point(|e| e.key.as_ref() < key);
        let mut hi = lo;
        while hi < self.entries.len() && self.entries[hi].key.as_ref() == key {
            if self.entries[hi].candidate.as_ref() == candidate {
                if score > self.entries[hi].score {
                    self.entries[hi].score = score;
                    // 重新維護該 key 區間的權重降冪排序
                    let mut group_end = hi + 1;
                    while group_end < self.entries.len()
                        && self.entries[group_end].key.as_ref() == key
                    {
                        group_end += 1;
                    }
                    self.entries[lo..group_end].sort_by(|a, b| {
                        b.score
                            .total_cmp(&a.score)
                            .then_with(|| a.candidate.as_ref().cmp(b.candidate.as_ref()))
                    });
                }
                return;
            }
            hi += 1;
        }

        // 在 [lo..hi] 中找到正確的降冪插入位置
        let insert_pos = lo
            + self.entries[lo..hi].partition_point(|e| {
                e.score > score
                    || (e.score.to_bits() == score.to_bits()
                        && e.candidate.as_ref() < candidate.as_str())
            });
        self.entries.insert(
            insert_pos,
            LexiconEntry {
                key: Cow::Owned(key.to_string()),
                candidate: Cow::Owned(candidate),
                score,
            },
        );
    }

    /// O(log N) 檢查是否存在任何以 `prefix` 開頭的詞條（零配置）
    pub fn has_prefix(&self, prefix: &str) -> bool {
        let lo = self.entries.partition_point(|e| e.key.as_ref() < prefix);
        lo < self.entries.len() && self.entries[lo].key.starts_with(prefix)
    }

    /// 精確匹配節點（依權重由高到低回傳）
    pub fn find_exact(&self, key: &str) -> Vec<(String, f64)> {
        let lo = self.entries.partition_point(|e| e.key.as_ref() < key);
        let mut results = Vec::new();
        let mut idx = lo;
        while idx < self.entries.len() && self.entries[idx].key.as_ref() == key {
            let e = &self.entries[idx];
            results.push((e.candidate.as_ref().to_string(), e.score));
            idx += 1;
        }
        results
    }

    /// 前綴搜尋所有候選項目（依權重由高到低，最多返回 `limit` 筆）
    pub fn find_prefix(&self, prefix: &str, limit: usize) -> Vec<(String, f64)> {
        if limit == 0 {
            return Vec::new();
        }

        let lo = self.entries.partition_point(|e| e.key.as_ref() < prefix);
        if lo >= self.entries.len() || !self.entries[lo].key.starts_with(prefix) {
            return Vec::new();
        }

        let hi = lo + self.entries[lo..].partition_point(|e| e.key.starts_with(prefix));
        let slice = &self.entries[lo..hi];

        // 快速路徑 1：僅取最高分 1 筆（零中介配置）
        if limit == 1 {
            let mut best_idx = 0usize;
            let mut best_score = slice[0].score;
            for (i, e) in slice.iter().enumerate().skip(1) {
                if e.score > best_score {
                    best_score = e.score;
                    best_idx = i;
                }
            }
            let best = &slice[best_idx];
            return vec![(best.candidate.as_ref().to_string(), best.score)];
        }

        // 快速路徑 2：總筆數不超過 limit，直接依索引排序後複製
        if slice.len() <= limit {
            let mut idxs: Vec<usize> = (0..slice.len()).collect();
            idxs.sort_unstable_by(|&a, &b| {
                slice[b]
                    .score
                    .total_cmp(&slice[a].score)
                    .then_with(|| slice[a].candidate.as_ref().cmp(slice[b].candidate.as_ref()))
            });
            return idxs
                .into_iter()
                .map(|i| (slice[i].candidate.as_ref().to_string(), slice[i].score))
                .collect();
        }

        // 一般路徑：以大小為 limit 的 min-heap 追蹤最高分索引，僅對最終勝出者分配 String
        let mut heap: BinaryHeap<MinHeapItem> = BinaryHeap::with_capacity(limit + 1);
        for (i, e) in slice.iter().enumerate() {
            if heap.len() < limit {
                heap.push(MinHeapItem {
                    score: e.score,
                    idx: i,
                });
            } else if let Some(min_top) = heap.peek() {
                if e.score > min_top.score {
                    heap.pop();
                    heap.push(MinHeapItem {
                        score: e.score,
                        idx: i,
                    });
                }
            }
        }

        let mut winners: Vec<MinHeapItem> = heap.into_vec();
        winners.sort_unstable_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then_with(|| slice[a.idx].candidate.as_ref().cmp(slice[b.idx].candidate.as_ref()))
        });
        winners
            .into_iter()
            .map(|item| {
                let e = &slice[item.idx];
                (e.candidate.as_ref().to_string(), e.score)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_static_bulk_build_dedup_and_order() {
        let trie = PrefixTrie::from_static_entries(vec![
            ("ㄅㄚ", "巴", 1200.0),
            ("ㄅㄚ", "八", 1400.0),
            ("ㄅㄚ", "巴", 1300.0), // 重複詞條應保留較高分 1300.0
            ("ㄅㄚˋ", "爸", 1500.0),
            ("ㄅㄚㄅㄚ", "爸爸", 1600.0),
            ("ㄆㄚ", "趴", 1100.0),
        ]);

        assert_eq!(trie.len(), 5);
        assert_eq!(
            trie.find_exact("ㄅㄚ"),
            vec![("八".to_string(), 1400.0), ("巴".to_string(), 1300.0)]
        );
        assert!(trie.has_prefix("ㄅㄚ"));
        assert!(!trie.has_prefix("ㄇㄚ"));
        assert_eq!(
            trie.find_prefix("ㄅㄚ", 2),
            vec![("爸爸".to_string(), 1600.0), ("爸".to_string(), 1500.0)]
        );
        assert_eq!(trie.find_prefix("ㄅㄚ", 1), vec![("爸爸".to_string(), 1600.0)]);
        assert!(trie.find_prefix("ㄅㄚ", 0).is_empty());
    }

    #[test]
    fn test_dynamic_insert_updates_higher_score_and_preserves_order() {
        let mut trie = PrefixTrie::new();
        trie.insert("app", "app".to_string(), 500.0);
        trie.insert("apple", "apple".to_string(), 920.0);
        trie.insert("apply", "apply".to_string(), 800.0);
        trie.insert("app", "app".to_string(), 400.0); // 較低分不覆蓋
        trie.insert("app", "app".to_string(), 950.0); // 較高分覆蓋

        assert_eq!(trie.find_exact("app"), vec![("app".to_string(), 950.0)]);
        assert_eq!(
            trie.find_prefix("app", 2),
            vec![("app".to_string(), 950.0), ("apple".to_string(), 920.0)]
        );
    }
}
