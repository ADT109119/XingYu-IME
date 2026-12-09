use crate::lexicon::{CustomDictionary, PrefixTrie};

/// 常見 2～3 字母英文單字與開發／日常縮寫（已按字典序排列以便 binary_search）
const COMMON_SHORT_ENGLISH: &[&str] = &[
    "ai", "am", "an", "api", "ar", "as", "at", "be", "by", "cd", "ci", "cli", "cpu", "css",
    "db", "del", "dev", "do", "dom", "env", "esc", "fn", "git", "go", "gpu", "he", "hi", "hr",
    "id", "ide", "if", "ime", "in", "int", "io", "ip", "is", "it", "jpg", "js", "len", "llm",
    "mac", "max", "me", "min", "ml", "mut", "my", "no", "npm", "obj", "of", "ok", "on", "ops",
    "or", "os", "pc", "pdf", "pm", "png", "pr", "pub", "py", "qa", "ram", "ref", "sdk", "so",
    "sql", "ssh", "str", "svg", "tab", "tar", "to", "ts", "tv", "ui", "up", "url", "us", "ux",
    "val", "var", "vec", "vr", "vs", "we", "zip",
];

/// 極短高歧義英文詞（用於第 1 頁 `[英]` 雙軌保底候選）
const CONTEXT_AMBIGUOUS_SHORT_ENGLISH: &[&str] = &["a", "ai", "i", "ui", "up"];

/// 判定低頻門檻：若某單音節一聲注音在詞庫中最高分低於此值（例如無對應常用一聲字，
/// 或僅存在極罕見擴展漢字如 `ㄙㄟ` -> `㩙(300)`），則於未標調狀態讓位給精確英文單字；
/// 帶聲調輸入（例如 `go6` -> `誰`、`so4` -> `內`）仍完全正常走中文。
const RARE_FIRST_TONE_THRESHOLD: f64 = 500.0;

/// 高頻精確英文單字門檻：命中此分數以上的精確英文詞（如 run=870, key=870, leg=840, lag=750, ill=750, tty=760）
/// 不會被低頻一聲疊詞（如「雞絲」1184、「吃吃」1389、「凹凹」990）或非正序容錯詞組（如 key->咯吱、leg->高師、lag->貓屍）搶走；
/// 正序常用中文詞組（如「機師」1466.5、「今天」3800）仍由中文勝出。
pub const HIGH_FREQ_ENGLISH_EXACT_THRESHOLD: f64 = 700.0;
pub const STRONG_CHINESE_PHRASE_BLOCK_THRESHOLD: f64 = 1450.0;

pub fn is_common_short_english(lower: &str) -> bool {
    COMMON_SHORT_ENGLISH.binary_search(&lower).is_ok()
}

pub fn is_context_ambiguous_short_english(lower: &str) -> bool {
    CONTEXT_AMBIGUOUS_SHORT_ENGLISH.binary_search(&lower).is_ok()
}

pub fn is_high_freq_or_known_short_english(lower: &str, english_lexicon: &PrefixTrie) -> bool {
    if is_common_short_english(lower) {
        return true;
    }
    english_lexicon
        .find_exact(lower)
        .first()
        .map_or(false, |(_, score)| *score >= HIGH_FREQ_ENGLISH_EXACT_THRESHOLD)
}

/// 判斷前一個以空白結尾的詞是否可於「緊接確定英文單字」時回溯翻正為英文：
/// - 單字母僅限真正英文單詞 `"i"` / `"a"`（避免 `t `(吃)、`u `(一)、`g `(師) 等常用一聲單字在 `吃 pizza`、`一 apple` 時被誤翻成英文）
/// - 2～6 字母英文詞僅於「該音節無常用一聲中文字」，或「位於句首且屬高歧義短英文 (`ai`/`ui`/`up`)」時回溯，
///   保護句中常用一聲中文字不被後續英文單字誤翻
pub fn is_retrospective_english_prefix_word(
    lower: &str,
    prev_idx: usize,
    prev_zy: &str,
    english_lexicon: &PrefixTrie,
    chinese_lexicon: &PrefixTrie,
    custom_dict: &CustomDictionary,
) -> bool {
    if lower.is_empty() || lower.len() > 6 || !lower.chars().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    if lower.len() == 1 {
        return matches!(lower, "i" | "a");
    }
    if !is_dual_track_english_word(lower, english_lexicon) {
        return false;
    }
    if prev_idx == 0 && matches!(lower, "ai" | "ui" | "up") {
        return true;
    }
    !has_strong_first_tone_chinese(prev_zy, chinese_lexicon, custom_dict)
}

/// 判斷短 ASCII 字串是否具備雙軌候選（在中文候選第 1 頁保底顯示 `[英]` 項目）的資格
pub fn is_dual_track_english_word(lower: &str, english_lexicon: &PrefixTrie) -> bool {
    if lower.is_empty() || lower.len() > 6 || !lower.chars().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    is_context_ambiguous_short_english(lower)
        || is_common_short_english(lower)
        || !english_lexicon.find_exact(lower).is_empty()
}

fn has_strong_first_tone_chinese(
    zy: &str,
    chinese_lexicon: &PrefixTrie,
    custom_dict: &CustomDictionary,
) -> bool {
    if !custom_dict.query(zy).is_empty() {
        return true;
    }
    chinese_lexicon
        .find_exact(zy)
        .first()
        .map_or(false, |(_, score)| *score >= RARE_FIRST_TONE_THRESHOLD)
}

/// 判斷整段未標調純英文字母輸入是否應優先走英文路徑
#[allow(clippy::too_many_arguments)]
pub fn should_prefer_english_whole(
    core_lower: &str,
    non_punct_syl_count: usize,
    single_syl_zhuyin: Option<&str>,
    single_syl_canonical_order: bool,
    has_any_multi_phrase: bool,
    english_lexicon: &PrefixTrie,
    chinese_lexicon: &PrefixTrie,
    custom_dict: &CustomDictionary,
) -> bool {
    if has_any_multi_phrase || core_lower.is_empty() {
        return false;
    }

    // 自訂辭典命中英文鍵值時優先讓給自訂 / 英文路徑
    if !custom_dict.query(core_lower).is_empty() {
        return true;
    }

    match core_lower.len() {
        1 => {
            // 單字母 'a' 在大千鍵盤對應純聲母 ㄇ（無一聲對應漢字），卻是英文最高頻冠詞 (1000)，
            // 因此單獨輸入 'a' 優先走英文（候選列仍保留 [注] ㄇ，拼字 a8/a83/ai 等不受影響）；
            // 'i' (喔) 等具有真實漢字或注音文直出（c->ㄏ）者維持注音優先。
            core_lower == "a"
        }
        2 => {
            let is_exact_en = is_common_short_english(core_lower)
                || !english_lexicon.find_exact(core_lower).is_empty();
            if !is_exact_en {
                return false;
            }
            if non_punct_syl_count >= 2 {
                // 拆成兩個獨立未標調注音符號且無雙字中文詞（如 ok/in/is/it/if/on/pr/js）-> 優先英文
                return true;
            }
            // 單音節 2 字母英文（如 go/do/so/to/no/hi/ux vs up/ai/ui）：
            if !single_syl_canonical_order {
                // 未標調且非正序拼合（例如 ux = ㄧ+ㄌ 被容錯重排成 ㄌㄧ）：優先視為英文縮寫；
                // 若帶明確聲調（如 ux4 -> 力）不進入此分支，仍保有順序容錯。
                return true;
            }
            if let Some(zy) = single_syl_zhuyin {
                // 無常用一聲中文字（go/do/so/to/no/hi）時優先走英文；
                // 若為常用一聲中文（up=因、ai=摸、ui=唷）則維持中文優先並透過第 1 頁 [英] 雙軌共存
                !has_strong_first_tone_chinese(zy, chinese_lexicon, custom_dict)
            } else {
                true
            }
        }
        _ => {
            // >= 3 字母：維持既有的精確命中、常見 3 字母科技縮寫或多音節前綴命中邏輯，保護 rup/rul/ful/vul 單音節注音
            is_common_short_english(core_lower)
                || !english_lexicon.find_exact(core_lower).is_empty()
                || (non_punct_syl_count >= 2 && !english_lexicon.find_prefix(core_lower, 1).is_empty())
        }
    }
}

/// 判斷中英混打句尾（最後一個明確聲調之後的未標調純英文字母）是否應保持為英文
#[allow(clippy::too_many_arguments)]
pub fn should_prefer_english_tail(
    tail_lower: &str,
    tail_syl_count: usize,
    single_syl_zhuyin: Option<&str>,
    single_syl_canonical_order: bool,
    tail_has_multi_phrase: bool,
    tail_has_invalid_zhuyin: bool,
    english_lexicon: &PrefixTrie,
    chinese_lexicon: &PrefixTrie,
    custom_dict: &CustomDictionary,
) -> bool {
    if tail_has_multi_phrase || tail_lower.len() < 2 {
        return false;
    }

    if tail_lower.len() == 2 {
        let is_exact_en = is_common_short_english(tail_lower)
            || !english_lexicon.find_exact(tail_lower).is_empty();
        if !is_exact_en {
            return false;
        }
        if tail_syl_count >= 2 || !single_syl_canonical_order {
            // 如「這是ok」、「我in」、「這個pr」、「這是ux」
            return true;
        }
        // 單音節 2 字母句尾（如「我go」-> 無常用一聲「ㄕㄟ」；「我go6」因有聲調不走此路徑，仍為「我誰」）
        return single_syl_zhuyin
            .map_or(true, |zy| !has_strong_first_tone_chinese(zy, chinese_lexicon, custom_dict));
    }

    // >= 3 字母：命中英文詞庫、常見縮寫、含無法組成國語注音的字母序列（如 think/react/vscode），或多音節英文前綴
    is_common_short_english(tail_lower)
        || tail_has_invalid_zhuyin
        || !english_lexicon.find_exact(tail_lower).is_empty()
        || (tail_syl_count >= 2 && !english_lexicon.find_prefix(tail_lower, 1).is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_short_english_table_is_sorted() {
        for pair in COMMON_SHORT_ENGLISH.windows(2) {
            assert!(
                pair[0] < pair[1],
                "COMMON_SHORT_ENGLISH must be strictly sorted: {} >= {}",
                pair[0],
                pair[1]
            );
        }
        for pair in CONTEXT_AMBIGUOUS_SHORT_ENGLISH.windows(2) {
            assert!(
                pair[0] < pair[1],
                "CONTEXT_AMBIGUOUS_SHORT_ENGLISH must be strictly sorted: {} >= {}",
                pair[0],
                pair[1]
            );
        }
    }
}
