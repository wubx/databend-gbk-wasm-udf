-- All three output columns should be true.
-- Separate arguments in the same SELECT also exercise result isolation.
SELECT
    gbk_to_utf8_wasm(from_base64('1tDOxA==')) = '中文' AS chinese_ok,
    gbk_to_utf8_wasm(from_base64('')) = '' AS empty_ok,
    gbk_to_utf8_wasm(NULL) IS NULL AS null_ok;

-- Expected: 1=中文, 2=empty string, 3=NULL, 4=ASCII, 5=A followed by LF and B.
SELECT id, gbk_to_utf8_wasm(from_base64(v)) AS decoded
FROM (VALUES (1, '1tDOxA=='), (2, ''), (3, NULL), (4, 'QVNDSUk='), (5, 'QQpC')) t(id, v)
ORDER BY id;

-- Optional negative check: run separately; expected to fail, not return replacement text.
-- SELECT gbk_to_utf8_wasm(from_base64('gQ=='));
