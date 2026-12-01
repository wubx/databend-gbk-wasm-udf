use arrow_udf::function;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use encoding_rs::GBK;

fn decode_bytes(input: &[u8]) -> Result<String, &'static str> {
    GBK.decode_without_bom_handling_and_without_replacement(input)
        .map(|text| text.into_owned())
        .ok_or("Invalid or incomplete GBK input")
}

/// Decode using encoding_rs's WHATWG GBK semantics, without replacement.
/// Malformed input traps the Wasm call instead of silently returning NULL.
/// This is not an exact substitute for Python's strict CP936 codec: see README.
#[function("gbk_to_utf8(binary) -> string", output = "eval_gbk_to_utf8")]
#[function(
    "gbk_to_utf8(largebinary) -> string",
    output = "eval_large_gbk_to_utf8"
)]
fn gbk_to_utf8(input: &[u8]) -> String {
    decode_bytes(input).expect("Invalid or incomplete GBK input")
}

#[function("base64_gbk_to_utf8(string) -> string", output = "eval_base64_gbk")]
#[function(
    "base64_gbk_to_utf8(largestring) -> string",
    output = "eval_large_base64_gbk"
)]
fn base64_gbk_to_utf8(input: &str) -> String {
    let compact: String = input.chars().filter(|ch| !ch.is_whitespace()).collect();
    let bytes = STANDARD.decode(compact).expect("Invalid Base64 input");
    decode_bytes(&bytes).expect("Invalid or incomplete GBK input")
}

#[cfg(test)]
mod tests {
    use super::{
        base64_gbk_to_utf8, decode_bytes, eval_base64_gbk, eval_gbk_to_utf8, eval_large_base64_gbk,
        eval_large_gbk_to_utf8,
    };
    use arrow_array::{
        Array, BinaryArray, LargeBinaryArray, LargeStringArray, RecordBatch, StringArray,
    };
    use arrow_schema::{DataType, Field, Schema};
    use std::sync::Arc;

    #[test]
    fn decodes_chinese() {
        assert_eq!(decode_bytes(&[0xd6, 0xd0, 0xce, 0xc4]).unwrap(), "中文");
    }

    #[test]
    fn preserves_ascii_and_controls() {
        assert_eq!(
            decode_bytes(b"line1\r\nline2\t\0").unwrap(),
            "line1\r\nline2\t\0"
        );
    }

    #[test]
    fn handles_empty() {
        assert_eq!(decode_bytes(b"").unwrap(), "");
    }

    #[test]
    fn rejects_malformed_sequences() {
        for input in [&[0x81][..], &[0xff], &[0x81, 0x7f], &[0x81, 0x30]] {
            assert!(decode_bytes(input).is_err(), "{input:x?}");
        }
    }

    #[test]
    fn documents_whatwg_extension_behavior() {
        assert_eq!(decode_bytes(&[0x80]).unwrap(), "€");
        assert_eq!(decode_bytes(&[0x81, 0x30, 0x81, 0x30]).unwrap(), "\u{80}");
    }

    #[test]
    fn base64_decodes_whitespace_and_empty() {
        assert_eq!(base64_gbk_to_utf8("1tDOxA=="), "中文");
        assert_eq!(base64_gbk_to_utf8(" 1tDO\nxA==\t"), "中文");
        assert_eq!(base64_gbk_to_utf8(""), "");
    }

    #[test]
    fn base64_arrow_batches_propagate_null() {
        for large in [false, true] {
            let data_type = if large {
                DataType::LargeUtf8
            } else {
                DataType::Utf8
            };
            let schema = Arc::new(Schema::new(vec![Field::new("input", data_type, true)]));
            let values = vec![Some("1tDOxA=="), None, Some("")];
            let column: Arc<dyn Array> = if large {
                Arc::new(LargeStringArray::from(values))
            } else {
                Arc::new(StringArray::from(values))
            };
            let input = RecordBatch::try_new(schema, vec![column]).unwrap();
            let output = if large {
                eval_large_base64_gbk(&input).unwrap()
            } else {
                eval_base64_gbk(&input).unwrap()
            };
            let actual = output
                .column(0)
                .as_any()
                .downcast_ref::<StringArray>()
                .unwrap();
            assert_eq!(actual.value(0), "中文");
            assert!(actual.is_null(1));
            assert_eq!(actual.value(2), "");
        }
    }

    #[test]
    #[should_panic(expected = "Invalid Base64 input")]
    fn base64_rejects_invalid_input() {
        base64_gbk_to_utf8("not-base64");
    }

    #[test]
    fn handles_databend_large_binary_batch() {
        let schema = Arc::new(Schema::new(vec![Field::new(
            "input",
            DataType::LargeBinary,
            true,
        )]));
        let values: Vec<Option<&[u8]>> = vec![Some(&[0xd6, 0xd0, 0xce, 0xc4]), None, Some(b"")];
        let input =
            RecordBatch::try_new(schema, vec![Arc::new(LargeBinaryArray::from(values))]).unwrap();
        let output = eval_large_gbk_to_utf8(&input).unwrap();
        let actual = output
            .column(0)
            .as_any()
            .downcast_ref::<StringArray>()
            .unwrap();
        assert_eq!(actual.value(0), "中文");
        assert!(actual.is_null(1));
        assert_eq!(actual.value(2), "");
    }

    #[test]
    fn propagates_null_in_arrow_batch() {
        let schema = Arc::new(Schema::new(vec![Field::new(
            "input",
            DataType::Binary,
            true,
        )]));
        let values: Vec<Option<&[u8]>> = vec![Some(&[0xd6, 0xd0, 0xce, 0xc4]), None, Some(b"")];
        let input =
            RecordBatch::try_new(schema, vec![Arc::new(BinaryArray::from(values))]).unwrap();
        let output = eval_gbk_to_utf8(&input).unwrap();
        let actual = output
            .column(0)
            .as_any()
            .downcast_ref::<StringArray>()
            .unwrap();
        assert_eq!(actual.len(), 3);
        assert_eq!(actual.value(0), "中文");
        assert!(actual.is_null(1));
        assert_eq!(actual.value(2), "");
    }
}
