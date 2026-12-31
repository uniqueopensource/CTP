use ctp_core::*;
use proptest::prelude::*;
use serde_json::Value;
fn split(v: &mut shield::Vault, s: &str) -> String {
    let mut decoder = shield::stream::Decoder::default();
    let mut output = String::new();
    for b in s.as_bytes() {
        output += &decoder.push(v, &[*b], false, 1).unwrap()
    }
    output + &decoder.push(v, &[], true, 1).unwrap()
}
#[test]
fn vectors() {
    let mut n = 0;
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/vectors");
    for p in std::fs::read_dir(dir).unwrap() {
        let p = p.unwrap().path();
        let v: Value = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        let x = v["input"].as_str().unwrap();
        let mode = serde_json::from_value(v["mode"].clone()).unwrap();
        let e = Engine::new(v["policy"].as_str().unwrap_or("")).unwrap();
        let mut st = e.state(1);
        let r = e.transform(x, mode, &mut st, 1);
        n += 1;
        if v["block"] == true {
            assert!(matches!(r, Err(Error::Policy)));
            continue;
        }
        let y = r.unwrap();
        if let Some(key) = v["public_key"].as_str() {
            let mut pk = [0; 32];
            hex::decode_to_slice(key, &mut pk).unwrap();
            let receipt: Receipt = serde_json::from_value(v["signed_receipt"].clone()).unwrap();
            assert_eq!(
                receipt.verify(Some(&pk), Some(x), Some(&y.payload)).is_ok(),
                v["valid"].as_bool().unwrap()
            );
        }
        if let Some(s) = v["expected"].as_str() {
            assert_eq!(s, y.payload, "{p:?}")
        }
        if let Some(s) = v["contains"].as_str() {
            assert!(y.payload.contains(s), "{p:?}")
        }
        if let Some(s) = v["digest"].as_str() {
            assert_eq!(s, y.pointers[0].digest)
        }
        if let Some(s) = v["hash_in"].as_str() {
            assert_eq!(s, y.receipt.hash_in)
        }
        for binary in [false, true] {
            assert_eq!(
                Envelope::decode(&y.encode(binary).unwrap(), binary).unwrap(),
                y
            )
        }
        if v["split"] == true {
            assert_eq!(split(&mut st.vault, &y.payload), x)
        }
        assert_eq!(st.restore(&y, 1).unwrap(), x);
    }
    println!("{n} vectors passed");
    assert!(n >= 39)
}
#[test]
fn quoted_table_separators() {
    for sep in [',', '\t', '|'] {
        let row = format!("1{sep}\"one{sep}two\"{sep}3\n");
        let input = format!("id{sep}name{sep}count\n{}", row.repeat(24));
        assert_eq!(detect::classify(&input), "table");
        let engine = Engine::new("").unwrap();
        let mut state = engine.state(1);
        let view = engine.transform(&input, Mode::Pack, &mut state, 1).unwrap();
        let expected = format!("$0=\"one{sep}two\"\n1|$0|3\n");
        assert!(view.payload.contains(&expected));
        assert_eq!(state.restore(&view, 1).unwrap(), input);
    }
}

#[test]
fn integrity() {
    let engine = Engine::new("").unwrap();
    let mut state = engine.state(1);
    let mut v = engine
        .transform("dev@example.com", Mode::Pipe, &mut state, 1)
        .unwrap();
    assert!(
        !String::from_utf8(v.encode(false).unwrap())
            .unwrap()
            .contains("dev@example.com")
    );
    let key = ed25519_dalek::SigningKey::from_bytes(&[7; 32]);
    let pk = key.verifying_key().to_bytes();
    v.receipt.sign(&key.to_bytes()).unwrap();
    v.receipt
        .verify(Some(&pk), Some("dev@example.com"), Some(&v.payload))
        .unwrap();
    v.receipt.masked_count += 1;
    assert!(v.receipt.verify(Some(&pk), None, None).is_err());
    assert!(state.vault.restore(&v.payload, 1801).is_err());
}
#[test]
fn edge_cases() {
    let e = Engine::new("[shield]\ncustom=['abcde','defgh']").unwrap();
    let mut state = e.state(1);
    let x = "[[EMAIL_1]][dev@example.com] abcdefgh😄\0[[[[[";
    let y = e.transform(x, Mode::Shield, &mut state, 1).unwrap();
    assert!(y.payload.contains("[[CUSTOM_1]]"));
    assert_eq!(split(&mut state.vault, &y.payload), x);
    let x = "a@example.com ".repeat(900);
    let mut st = e.state(1);
    let mut y = e.transform(&x, Mode::Pipe, &mut st, 1).unwrap();
    assert!(
        !serde_json::to_string(&st.store)
            .unwrap()
            .contains("example.com")
    );
    assert_eq!(st.restore(&y, 1).unwrap(), x);
    y.pointers[0].start = 1;
    assert!(st.restore(&y, 1).is_err());
}
proptest! {
 #[test]
 fn arbitrary_unicode(x in "(?s).{0,400}",z in "(\\[|\\]|📁|x@y.org |@ref:12345678 |abcd|\\r\\n){0,45}"){
 let e=Engine::new("").unwrap();let x=x+&z;
 for m in [Mode::Pack,Mode::Shield,Mode::Pipe]{let mut st=e.state(1);let y=e.transform(&x,m,&mut st,1).unwrap();prop_assert_eq!(st.restore(&y,1).unwrap(),x.clone());if m==Mode::Shield{prop_assert_eq!(split(&mut st.vault,&y.payload),x.clone())}}
 }
}

#[test]
fn all_native_grammars_and_focus() {
    for (lang, head, body, end) in [
        ("rust", "fn work(){", " let _ = 4;", "}"),
        (
            "typescript",
            "function work():void {",
            " console.log(4);",
            "}",
        ),
        ("javascript", "function work(){", " console.log(4);", "}"),
        (
            "python",
            "def work():\n    \"\"\"doc\"\"\"\n",
            "    print(4)\n",
            "",
        ),
        ("go", "package demo\nfunc work(){", " println(4);", "}"),
        ("c", "void work(){", " foo(4);", "}"),
        ("java", "class A {void work(){", " foo(4);", "}}"),
        ("sql", "SELECT * FROM work WHERE id IN (", " 123,", " 0);"),
    ] {
        let src = format!("{head}{}{end}", body.repeat(80));
        let policy = format!("[pack]\ncontent_type='{lang}'");
        let e = Engine::new(&policy).unwrap();
        let mut st = e.state(1);
        let out = e.transform(&src, Mode::Pack, &mut st, 1).unwrap();
        assert!(out.payload.contains("@ref:"), "grammar {lang}");
        assert!(out.payload.contains("work"));
        if lang == "python" {
            assert!(out.payload.contains("doc"))
        }
        assert_eq!(st.restore(&out, 1).unwrap(), src);
        let focus = Engine::new(&(policy + "\nfocus=['work']")).unwrap();
        let out = focus
            .transform(&src, Mode::Pack, &mut focus.state(1), 1)
            .unwrap();
        assert_eq!(out.payload, src);
    }
}
#[test]
fn reject_trailing_data_and_wrong_keys() {
    let e = Engine::new("").unwrap();
    let mut v = e.transform("abc", Mode::Pack, &mut e.state(1), 1).unwrap();
    for cbor in [true, false] {
        let mut b = v.encode(cbor).unwrap();
        b.push(0);
        assert!(Envelope::decode(&b, cbor).is_err());
    }
    v.receipt.sign(&[1; 32]).unwrap();
    assert!(v.receipt.verify(Some(&[9; 32]), None, None).is_err());
    assert!(v.receipt.verify(None, Some("abc"), None).is_err());
}
#[test]
fn log_trace_and_preservation() {
    let trace = "ERROR server stopped\n  frame 1\n  frame 2\n";
    let s = format!(
        "{}{}{}",
        "INFO boot\n".repeat(200),
        trace,
        "INFO ok\n".repeat(150)
    );
    let e = Engine::new("").unwrap();
    let mut st = e.state(4);
    let y = e.transform(&s, Mode::Pack, &mut st, 4).unwrap();
    assert!(y.payload.contains(trace));
    assert_eq!(st.restore(&y, 4).unwrap(), s);
    assert!(Engine::new("[shield]\ncustom=['(']").is_err());
}
