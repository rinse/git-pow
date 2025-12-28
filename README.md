# Git PoW Commit

Git Commitのハッシュ値を前n桁を任意の文字列に固定します。

`git-pow commit`コマンドを実行すると、現在の`HEAD`に対応するコミットを生成します。
新しいコミットはハッシュ値の前7桁が`0`になります。

```bash
git-pow commit
```

## 仕様

コミットハッシュの探索は、コミットメッセージｎの末尾に`pow: <NONCE>`という文を追加する形で行います。

コマンドの引数の全体は以下の通りです。

```bash
git-pow commit <COMMIT_REF> --header <STRING> --value <STRING> --hash
```

デフォルト値は以下の通りです。

|commit ref|header| value | hash |
|:--------:|:----:|:-----:|:----:|
|   HEAD   | pow  |0000000|sha-1 |

`git-pow commit`コマンドは、新しいコミットハッシュを標準出力に出力します。
例：

```bash
$ git-pow commit
00000004fd579756514831a4b58a7b978b9f1205
```

現在のHEADを書き換えるのは`git reset`などの通常のGitコマンドを用います。

## 実装

1. `<COMMIT_REF>`を解決して、コミットハッシュを得る
2. Git Objectを読む
    * `.git/object/`にzlibで圧縮されている
    * Commit objectの構造はGitの仕様を参照
3. 指定されたアルゴリズムでハッシュを計算し、コミットハッシュが得られることを確認する
4. Commit messagesとオブジェクトヘッダーの`<SIZE>`を書き換えて、sha-1ハッシュを取る
    * sha-1ハッシュが終了条件を満たすまで繰り返す

## Tech

- ハッシュ計算の速度のためRustを採用
- 標準ライブラリのハッシュ関数を使用する
- zlibの解凍には [flate2](https://crates.io/crates/flate2) を使用
- CLIの実装には [clap](https://crates.io/crates/clap) を使用
- packのことは考えない
- 署名のことは考えない

## Git Object

Object全体の構造は以下：

```
object = header + content
header = ASCII("<type> <size>") + NUL(0x00)
type   = "commit"
size   = content のバイト数を ASCII 10進で表したもの
content = commit 本文（後述）
```

`content`の構造は以下：

```
content = headers + "\n" + message
headers = 1行以上の headerLine の連結（各行末は "\n"）
message = 任意のバイト列（通常 UTF-8 テキストだがバイト列として扱う）
```

今回は`size`と`message`のみ変更するので、これだけで十分
