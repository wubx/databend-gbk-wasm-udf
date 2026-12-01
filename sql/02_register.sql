-- Upload databend_wasm_gbk.wasm to the Stage first; verify it with LIST.
-- No OR REPLACE: refuse to overwrite an existing function.
CREATE FUNCTION gbk_to_utf8_wasm(BINARY)
RETURNS STRING
LANGUAGE wasm
HANDLER = 'gbk_to_utf8'
AS $$@gbk_wasm_v0_1_0/databend_wasm_gbk.wasm$$;

-- Optional: Base64 STRING in, UTF-8 STRING out. Base64 and GBK decoding both run inside Wasm.
-- Call it directly; do not wrap it in a SQL lambda UDF (see README).
CREATE FUNCTION base64_gbk_to_utf8_wasm(STRING)
RETURNS STRING
LANGUAGE wasm
HANDLER = 'base64_gbk_to_utf8'
AS $$@gbk_wasm_v0_1_0/databend_wasm_gbk.wasm$$;
