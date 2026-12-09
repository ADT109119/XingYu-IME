pub mod custom_dict;
pub mod trie;

pub use custom_dict::CustomDictionary;
pub use trie::PrefixTrie;

/// 內建基礎詞庫建構器
pub struct BuiltinLexicon;

impl BuiltinLexicon {
    /// 載入常用中文詞條（注音 -> 中文詞條，包含單字與常見詞組）
    pub fn build_chinese_lexicon() -> PrefixTrie {
        let raw = include_str!("../../data/lexicon.txt");
        let mut entries = Vec::with_capacity(195_000);

        for line in raw.lines() {
            let mut parts = line.split('\t');
            if let (Some(zhuyin), Some(word), Some(score_str)) =
                (parts.next(), parts.next(), parts.next())
            {
                if let Ok(score) = score_str.parse::<f64>() {
                    entries.push((zhuyin, word, score));
                }
            }
        }

        PrefixTrie::from_static_entries(entries)
    }

    /// 載入常用英文詞庫（支援中英混打補全與行內半透明 Tab 自動補字）
    pub fn build_english_lexicon() -> PrefixTrie {
        let raw = include_str!("../../data/english_lexicon.txt");
        let mut entries = Vec::with_capacity(70_000);

        for line in raw.lines() {
            let mut parts = line.split('\t');
            if let (Some(word), Some(score_str)) = (parts.next(), parts.next()) {
                if let Ok(score) = score_str.parse::<f64>() {
                    entries.push((word, word, score));
                }
            }
        }

        PrefixTrie::from_static_entries(entries)
    }
}
