use crate::engine::FirstToneMode;
use crate::engine::user_db::UserAdaptiveDb;
use crate::engine::DualPathDecoder;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn ffi_guard<T, F: FnOnce() -> T>(fallback: T, f: F) -> T {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(fallback)
}

fn cstring_into_raw(s: String) -> *const c_char {
    CString::new(s)
        .unwrap_or_else(|_| CString::new("").expect("empty CString is valid"))
        .into_raw()
}

fn ffi_guard_cstring<F: FnOnce() -> String>(fallback: &str, f: F) -> *const c_char {
    let result = catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| fallback.to_string());
    cstring_into_raw(result)
}

#[no_mangle]
pub extern "C" fn smart_ime_new() -> *mut DualPathDecoder {
    ffi_guard(std::ptr::null_mut(), || {
        let engine = Box::new(DualPathDecoder::new());
        Box::into_raw(engine)
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_free(engine: *mut DualPathDecoder) {
    ffi_guard((), || {
        if !engine.is_null() {
            unsafe {
                drop(Box::from_raw(engine));
            }
        }
    });
}

#[no_mangle]
pub extern "C" fn smart_ime_push_char(engine: *mut DualPathDecoder, ch: u32) {
    ffi_guard((), || {
        if engine.is_null() {
            return;
        }
        if let Some(ch) = char::from_u32(ch) {
            let engine = unsafe { &mut *engine };
            engine.push_char(ch);
        }
    });
}

#[no_mangle]
pub extern "C" fn smart_ime_pop_char(engine: *mut DualPathDecoder) -> bool {
    ffi_guard(false, || {
        if engine.is_null() {
            return false;
        }
        let engine = unsafe { &mut *engine };
        engine.pop_char().is_some()
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_delete_forward(engine: *mut DualPathDecoder) -> bool {
    ffi_guard(false, || {
        if engine.is_null() {
            return false;
        }
        let engine = unsafe { &mut *engine };
        engine.delete_forward()
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_clear(engine: *mut DualPathDecoder) {
    ffi_guard((), || {
        if engine.is_null() {
            return;
        }
        let engine = unsafe { &mut *engine };
        engine.clear();
    });
}

#[no_mangle]
pub extern "C" fn smart_ime_is_empty(engine: *mut DualPathDecoder) -> bool {
    ffi_guard(true, || {
        if engine.is_null() {
            return true;
        }
        let engine = unsafe { &*engine };
        engine.is_empty()
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_get_preedit(engine: *mut DualPathDecoder) -> *const c_char {
    ffi_guard_cstring("", || {
        if engine.is_null() {
            return String::new();
        }
        let engine = unsafe { &*engine };
        engine.get_preedit_string()
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_get_candidates_json(
    engine: *mut DualPathDecoder,
    limit: usize,
) -> *const c_char {
    ffi_guard_cstring("[]", || {
        if engine.is_null() {
            return "[]".to_string();
        }
        let engine = unsafe { &*engine };
        let candidates = engine.get_candidates(limit);
        serde_json::to_string(&candidates).unwrap_or_else(|_| "[]".to_string())
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_get_composition_json(
    engine: *mut DualPathDecoder,
    limit: usize,
) -> *const c_char {
    ffi_guard_cstring("{}", || {
        if engine.is_null() {
            return "{}".to_string();
        }
        let engine = unsafe { &*engine };
        let snapshot = engine.get_composition_snapshot(limit);
        serde_json::to_string(&snapshot).unwrap_or_else(|_| "{}".to_string())
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_move_cursor_left(engine: *mut DualPathDecoder) -> bool {
    ffi_guard(false, || {
        if engine.is_null() {
            return false;
        }
        let engine = unsafe { &mut *engine };
        engine.move_cursor_left()
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_move_cursor_right(engine: *mut DualPathDecoder) -> bool {
    ffi_guard(false, || {
        if engine.is_null() {
            return false;
        }
        let engine = unsafe { &mut *engine };
        engine.move_cursor_right()
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_clear_cursor(engine: *mut DualPathDecoder) {
    ffi_guard((), || {
        if engine.is_null() {
            return;
        }
        let engine = unsafe { &mut *engine };
        engine.clear_cursor();
    });
}

#[no_mangle]
pub extern "C" fn smart_ime_has_active_cursor(engine: *mut DualPathDecoder) -> bool {
    ffi_guard(false, || {
        if engine.is_null() {
            return false;
        }
        let engine = unsafe { &*engine };
        engine.has_active_cursor()
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_select_candidate(engine: *mut DualPathDecoder, index: usize) -> bool {
    ffi_guard(false, || {
        if engine.is_null() {
            return false;
        }
        let engine = unsafe { &mut *engine };
        engine.apply_candidate_selection(index).is_some()
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_get_alternatives_json(
    engine: *mut DualPathDecoder,
    limit: usize,
) -> *const c_char {
    ffi_guard_cstring("[]", || {
        if engine.is_null() {
            return "[]".to_string();
        }
        let engine = unsafe { &*engine };
        let alts = engine.get_alternatives(limit);
        serde_json::to_string(&alts).unwrap_or_else(|_| "[]".to_string())
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_select_alternative(engine: *mut DualPathDecoder, index: usize) -> bool {
    ffi_guard(false, || {
        if engine.is_null() {
            return false;
        }
        let engine = unsafe { &mut *engine };
        engine.apply_alternative_selection(index).is_some()
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_accept_english_ghost(engine: *mut DualPathDecoder) -> bool {
    ffi_guard(false, || {
        if engine.is_null() {
            return false;
        }
        let engine = unsafe { &mut *engine };
        engine.accept_english_ghost()
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_commit_text(engine: *mut DualPathDecoder, text: *const c_char) {
    ffi_guard((), || {
        if engine.is_null() || text.is_null() {
            return;
        }
        let engine = unsafe { &mut *engine };
        if let Ok(s) = unsafe { CStr::from_ptr(text) }.to_str() {
            engine.commit_text(s);
        }
    });
}

#[no_mangle]
pub extern "C" fn smart_ime_load_custom_dict(
    engine: *mut DualPathDecoder,
    path: *const c_char,
) -> bool {
    ffi_guard(false, || {
        if engine.is_null() || path.is_null() {
            return false;
        }
        let engine = unsafe { &mut *engine };
        if let Ok(p) = unsafe { CStr::from_ptr(path) }.to_str() {
            engine.custom_dict.load_from_file(p).is_ok()
        } else {
            false
        }
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_init_user_db(
    engine: *mut DualPathDecoder,
    path: *const c_char,
) -> bool {
    ffi_guard(false, || {
        if engine.is_null() || path.is_null() {
            return false;
        }
        let engine = unsafe { &mut *engine };
        if let Ok(p) = unsafe { CStr::from_ptr(path) }.to_str() {
            if let Ok(db) = UserAdaptiveDb::open(p) {
                engine.user_db = db;
                return true;
            }
        }
        false
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_get_learning_stats(
    engine: *mut DualPathDecoder,
    out_unigrams: *mut usize,
    out_bigrams: *mut usize,
) {
    ffi_guard((), || {
        if engine.is_null() {
            return;
        }
        let engine = unsafe { &*engine };
        let (u, b) = engine.user_db.get_stats();
        if !out_unigrams.is_null() {
            unsafe {
                *out_unigrams = u;
            }
        }
        if !out_bigrams.is_null() {
            unsafe {
                *out_bigrams = b;
            }
        }
    });
}

#[no_mangle]
pub extern "C" fn smart_ime_get_learning_entries_json(
    engine: *mut DualPathDecoder,
    limit: usize,
) -> *const c_char {
    ffi_guard_cstring("{\"unigrams\":[],\"bigrams\":[]}", || {
        if engine.is_null() {
            return "{\"unigrams\":[],\"bigrams\":[]}".to_string();
        }
        let engine = unsafe { &*engine };
        let snapshot = engine.user_db.get_entries_snapshot(limit);
        serde_json::to_string(&snapshot)
            .unwrap_or_else(|_| "{\"unigrams\":[],\"bigrams\":[]}".to_string())
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_delete_learned_unigram(
    engine: *mut DualPathDecoder,
    word: *const c_char,
) -> bool {
    ffi_guard(false, || {
        if engine.is_null() || word.is_null() {
            return false;
        }
        let engine = unsafe { &mut *engine };
        let Ok(word_str) = unsafe { CStr::from_ptr(word) }.to_str() else {
            return false;
        };
        engine.user_db.delete_unigram(word_str).unwrap_or(false)
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_delete_learned_bigram(
    engine: *mut DualPathDecoder,
    prev_word: *const c_char,
    next_word: *const c_char,
) -> bool {
    ffi_guard(false, || {
        if engine.is_null() || prev_word.is_null() || next_word.is_null() {
            return false;
        }
        let engine = unsafe { &mut *engine };
        let (Ok(prev_str), Ok(next_str)) = (
            unsafe { CStr::from_ptr(prev_word) }.to_str(),
            unsafe { CStr::from_ptr(next_word) }.to_str(),
        ) else {
            return false;
        };
        engine
            .user_db
            .delete_bigram(prev_str, next_str)
            .unwrap_or(false)
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_clear_learning_db(engine: *mut DualPathDecoder) -> bool {
    ffi_guard(false, || {
        if engine.is_null() {
            return false;
        }
        let engine = unsafe { &mut *engine };
        engine.user_db.clear_all().is_ok()
    })
}

#[no_mangle]
pub extern "C" fn smart_ime_set_mixed_typing_enabled(
    engine: *mut DualPathDecoder,
    enabled: bool,
) {
    if engine.is_null() {
        return;
    }
    let engine = unsafe { &mut *engine };
    engine.set_mixed_typing_enabled(enabled);
}

#[no_mangle]
pub extern "C" fn smart_ime_set_first_tone_mode(engine: *mut DualPathDecoder, mode: u8) {
    if engine.is_null() {
        return;
    }
    let engine = unsafe { &mut *engine };
    engine.set_first_tone_mode(FirstToneMode::from_u8(mode));
}

#[no_mangle]
pub extern "C" fn smart_ime_free_string(s: *mut c_char) {
    ffi_guard((), || {
        if !s.is_null() {
            unsafe {
                drop(CString::from_raw(s));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    fn read_and_free(ptr: *const c_char) -> String {
        assert!(!ptr.is_null());
        let text = unsafe { CStr::from_ptr(ptr) }
            .to_str()
            .expect("FFI string should be valid UTF-8")
            .to_string();
        smart_ime_free_string(ptr as *mut c_char);
        text
    }

    #[test]
    fn test_ffi_null_pointer_safety() {
        let null_engine: *mut DualPathDecoder = ptr::null_mut();
        let dummy = CString::new("test").unwrap();

        smart_ime_free(null_engine);
        smart_ime_push_char(null_engine, 'a' as u32);
        assert!(!smart_ime_pop_char(null_engine));
        assert!(!smart_ime_delete_forward(null_engine));
        smart_ime_clear(null_engine);
        assert!(smart_ime_is_empty(null_engine));

        assert_eq!(read_and_free(smart_ime_get_preedit(null_engine)), "");
        assert_eq!(
            read_and_free(smart_ime_get_candidates_json(null_engine, 5)),
            "[]"
        );
        assert_eq!(
            read_and_free(smart_ime_get_composition_json(null_engine, 5)),
            "{}"
        );
        assert_eq!(
            read_and_free(smart_ime_get_alternatives_json(null_engine, 5)),
            "[]"
        );

        assert!(!smart_ime_move_cursor_left(null_engine));
        assert!(!smart_ime_move_cursor_right(null_engine));
        smart_ime_clear_cursor(null_engine);
        assert!(!smart_ime_has_active_cursor(null_engine));
        assert!(!smart_ime_select_candidate(null_engine, 0));
        assert!(!smart_ime_select_alternative(null_engine, 0));
        assert!(!smart_ime_accept_english_ghost(null_engine));

        smart_ime_commit_text(null_engine, dummy.as_ptr());
        smart_ime_commit_text(null_engine, ptr::null());
        assert!(!smart_ime_load_custom_dict(null_engine, dummy.as_ptr()));
        assert!(!smart_ime_load_custom_dict(null_engine, ptr::null()));
        assert!(!smart_ime_init_user_db(null_engine, dummy.as_ptr()));
        assert!(!smart_ime_init_user_db(null_engine, ptr::null()));

        let mut u = 99usize;
        let mut b = 99usize;
        smart_ime_get_learning_stats(null_engine, &mut u, &mut b);
        assert_eq!((u, b), (99, 99));

        assert_eq!(
            read_and_free(smart_ime_get_learning_entries_json(null_engine, 10)),
            "{\"unigrams\":[],\"bigrams\":[]}"
        );
        assert!(!smart_ime_delete_learned_unigram(null_engine, dummy.as_ptr()));
        assert!(!smart_ime_delete_learned_bigram(
            null_engine,
            dummy.as_ptr(),
            dummy.as_ptr()
        ));
        assert!(!smart_ime_clear_learning_db(null_engine));
        smart_ime_free_string(ptr::null_mut());
    }

    #[test]
    fn test_ffi_panic_guard_recovers_safely() {
        let recovered = ffi_guard(false, || {
            panic!("simulated internal panic");
        });
        assert!(!recovered);

        let recovered_str = read_and_free(ffi_guard_cstring("{}", || {
            panic!("simulated json panic");
        }));
        assert_eq!(recovered_str, "{}");
    }

    #[test]
    fn test_ffi_roundtrip_lifecycle() {
        let engine = smart_ime_new();
        assert!(!engine.is_null());
        assert!(smart_ime_is_empty(engine));

        for ch in "su3cl3".chars() {
            smart_ime_push_char(engine, ch as u32);
        }
        assert!(!smart_ime_is_empty(engine));
        assert_eq!(read_and_free(smart_ime_get_preedit(engine)), "你好");

        let comp_json = read_and_free(smart_ime_get_composition_json(engine, 5));
        assert!(comp_json.contains("\"preedit\":\"你好\""));

        let commit = CString::new("你好").unwrap();
        smart_ime_commit_text(engine, commit.as_ptr());
        assert!(smart_ime_is_empty(engine));

        smart_ime_free(engine);
    }
}
