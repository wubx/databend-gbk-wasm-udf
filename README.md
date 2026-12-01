# Databend GBK 转码 Wasm UDF

用 Rust 编写、编译成 Wasm 的 Databend UDF，把 GBK 编码的字节解码成 UTF-8 字符串。它是文章《不想等数据库发版，也不想暴露核心算法：Databend UDF 与 Wasm 实战选型指南》里 GBK 转码对比用到的 Wasm 实现。

> **先说结论：** Databend `v1.2.968-nightly` 已内置 `CONVERT_FROM(bytes, 'gbk')`。只做 GBK 转码时，内置函数更快（文中实测批量吞吐 711 MiB/s，本 Wasm 为 128 MiB/s）。本仓库适合用来学习 Wasm UDF 的写法、编译和部署流程，或在没有该内置函数的版本上使用。

仓库只包含源码和 SQL，不提供编译好的 `.wasm`，请按下文自行编译。

## 提供的函数

| SQL 函数（示例名） | Wasm 入口 `HANDLER` | 输入 | 输出 |
| --- | --- | --- | --- |
| `gbk_to_utf8_wasm` | `gbk_to_utf8` | `BINARY`（GBK 字节） | `STRING`（UTF-8） |
| `base64_gbk_to_utf8_wasm` | `base64_gbk_to_utf8` | `STRING`（Base64 包裹的 GBK 字节，允许夹带空白） | `STRING`（UTF-8） |

两个入口都同时导出了 Arrow `Binary`/`LargeBinary`（或 `Utf8`/`LargeUtf8`）签名。`NULL` 输入返回 `NULL`，空串返回空串。非法 Base64、截断或非法的 GBK 字节会让调用报错，不会静默替换成别的字符。

## 编译

需要 Rust 工具链 `1.99.0` 和 `wasm32-wasip1` 目标：

```bash
rustup toolchain install 1.99.0 --profile minimal
rustup target add wasm32-wasip1 --toolchain 1.99.0

cargo +1.99.0 test --locked
cargo +1.99.0 build --release --locked --target wasm32-wasip1
```

产物在 `target/wasm32-wasip1/release/databend_wasm_gbk.wasm`。

## 部署

前提：实例支持 Wasm UDF，并已在 Query 配置中启用 `enable_udf_wasm_script`。SQL 脚本都在 `sql/` 目录下。

1. **检查环境**：执行 `sql/00_precheck.sql`，确认配置已开启，函数名和 Stage 名没有被占用。
2. **创建 Stage**：执行 `sql/01_create_stage.sql`。
3. **上传模块**：在本地 BendSQL 中执行（网页 SQL 编辑器读不到本机文件），路径换成你机器上的绝对路径：

   ```sql
   PUT fs:///absolute/path/to/target/wasm32-wasip1/release/databend_wasm_gbk.wasm @gbk_wasm_v0_1_0/;
   LIST @gbk_wasm_v0_1_0/;
   ```

4. **注册函数**：执行 `sql/02_register.sql`。脚本没有用 `OR REPLACE`，不会覆盖已有的同名函数。
5. **冒烟测试**：执行 `sql/03_smoke_test.sql`，第一条查询的三列都应为 `true`。

## 使用

```sql
SELECT gbk_to_utf8_wasm(FROM_BASE64('1tDOxA=='));
-- 中文

SELECT base64_gbk_to_utf8_wasm('1tDOxA==');
-- 中文

-- 业务表
SELECT gbk_to_utf8_wasm(content_gbk) FROM your_table;
SELECT base64_gbk_to_utf8_wasm(content_base64) FROM your_table;
```

## 已知边界

- **字符集语义与 Python 不完全相同。** 本实现基于 `encoding_rs`，采用 WHATWG GBK 规则（含 GB18030 扩展）。部分扩展字节与 Python `bytes.decode('gbk', errors='strict')` 的结果不同：

  | 输入字节 | 本 Wasm | Python strict `gbk` |
  | --- | --- | --- |
  | `D6 D0 CE C4` | 中文 | 中文 |
  | `80` | €（U+20AC） | 报错 |
  | `81 30 81 30` | U+0080 | 报错 |
  | 截断的 `81`、非法的 `FF`、`81 7F` | 报错 | 报错 |

  替换已有的 Python 转码前，请用自己的数据做差分测试。
- **不要再套一层 SQL lambda UDF。** 在测试版本上，把 Wasm UDF 包进 SQL lambda 后，同一条 `SELECT` 里用不同实参调用两次，两列会返回同一个结果。需要 Base64 解码时直接用 `base64_gbk_to_utf8_wasm`。
- **只加载可信模块。** Databend 源码文档注明 Wasm UDF 目前没有执行超时，运行中的调用不响应查询取消。
- **测试范围有限。** 曾在自建 Databend Query `v1.2.962`（Linux x86_64）上实测通过，文章中的性能对比在 `v1.2.968-nightly` 上完成。其他版本、Databend Cloud 和旧内核环境未验证。

## License

[MIT](LICENSE)
