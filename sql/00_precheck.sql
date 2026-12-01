-- Read-only checks. Inspect all results before creating anything.
SELECT version();
SELECT name, value FROM system.configs WHERE name = 'enable_udf_wasm_script';
SELECT name FROM system.user_functions WHERE name = 'gbk_to_utf8_wasm';
SHOW STAGES;
-- Stop if gbk_to_utf8_wasm or gbk_wasm_v0_1_0 already exists.
