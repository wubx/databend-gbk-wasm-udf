-- Run only after checking the target and name ownership.
-- No IF NOT EXISTS: do not silently reuse somebody else's Stage.
CREATE STAGE gbk_wasm_v0_1_0;
-- Next: upload databend_wasm_gbk.wasm with local BendSQL PUT, as described in README.
