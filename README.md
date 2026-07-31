# rust-ownership

## 静的解析ツール

このプロジェクトでは、Rust の静的解析を行うために以下のコマンドを使います。

### 1. フォーマットチェック

コードの整形が正しいか確認します。

```bash
cargo fmt --check
```

### 2. Clippy による静的解析

潜在的なバグや改善候補を検出します。警告も含めて確認したい場合は次のコマンドを実行します。

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

> `clippy` が未インストールの場合は、まず `rustup component add clippy` を実行してください。

### 3. コンパイル確認

コードが正常にコンパイルできるかを確認します。

```bash
cargo check
```

### 実行の流れ

開発時は、まず次の順で実行すると確認しやすいです。

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo check
```
