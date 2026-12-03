# vrchat-toolkit-api

VRChat の REST API(`https://api.vrchat.cloud/api/1`)を叩くための薄い層。ライブラリのみで、
コマンドは持たない(`vrchat-toolkit` のサブコマンドは増やしていない)。

クライアント本体(再試行、429 の待ち直し、401 のフック、リクエスト間隔、差し替え可能な
`Clock`)は `reqwest-toolkit`(git 依存)にあり、この crate はそれを再エクスポートして
VRChat の既定値を足すだけ:

- `vrchat_toolkit_api::builder()` が `base_url` を `https://api.vrchat.cloud/api/1`、`User-Agent` を
  `vrchat-toolkit/<crate version>` にした `ClientBuilder` を返す
- `vrchat_toolkit_api::Client::builder()` はベース URL の無い汎用のビルダー(完全な URL だけを送れる)

## 使い方

```rust
use vrchat_toolkit_api::Error;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Error> {
    let mut client = vrchat_toolkit_api::builder()
        .user_agent("my-app/1.0")
        .cookie("auth=...")                                  // ログインで得た Cookie
        .header("X-Platform", "standalonewindows")
        .header("X-Client-Version", "1.0.0")
        .build();

    // セッションが切れた(401)ときに 1 回だけ呼ばれる。ここでログインし直して
    // Cookie を入れ直すと、同じリクエストがもう一度送られる。中で IO を待ってよい。
    client.on_unauthorized(|client| {
        Box::pin(async move {
            client.set_cookie("auth=...");                    // 実際はログインの結果
            Ok(())
        })
    });

    let me: serde_json::Value = client.get("/users/me").send().await?.json()?;
    println!("{}", me["displayName"]);

    let response = client
        .post("/avatars")
        .query("n", "100")
        .json(&serde_json::json!({ "name": "x" }))
        .send()
        .await?;
    println!("{} {}", response.status, response.text());
    Ok(())
}
```

リクエストは `client.get/post/put/patch/delete(path)` で組み立て、`.send().await` で送る。

| ビルダ | 中身 |
| --- | --- |
| `.query(name, value)` | クエリ(`%` エンコードされる) |
| `.header(name, value)` | そのリクエストだけのヘッダ |
| `.json(&value)` | JSON ボディ(`Content-Type: application/json`) |
| `.form([(name, value), ...])` | フォームボディ(`application/x-www-form-urlencoded`) |
| `.body(bytes)` | そのままのバイト列 |
| `.timeout(Duration)` | そのリクエストだけの接続/読みのタイムアウト |

`path` は `/` で始まる API パス(`/users/me`)。`http://` / `https://` で始まる完全な URL は
そのまま使われる。Cookie とクライアント共通のヘッダ(`ClientBuilder::header` /
`Client::set_header` で足したもの)は API と同じ origin(スキームとホスト・ポート)にだけ
送り、別ホスト(アップロード先など)や `https` から `http` へのダウングレードには送らない。
リクエスト単位の `.header(..)` は、そのリクエストの送り先が別ホストでもそのまま送る
(呼び出し側がそのホスト用の値を渡すため)。リダイレクトは追わない(3xx は `Error::Api`)。
追うと共通ヘッダが転送先へ漏れるため。

`.send()` は成功したとき `Response { status, headers, body: Vec<u8> }` を返す
(`.text()` / `.json::<T>()` つき)。

## 待ち方

### 429(too many requests)

1. `Retry-After` ヘッダがあれば、その秒数 + `retry_after_margin`(既定 5 秒)待つ。
   `retry_after_max`(既定 86400 秒)を超える値はそこで丸める。
2. ヘッダが無ければ `rate_limit_wait`(既定 3600 秒)待つ。
3. 1 回のリクエストにつき最大 `rate_limit_tries`(既定 5)回まで待ち直す。
4. `rate_limit_wait` が 0 なら 429 は待たずに即エラー(`Error::Api`、status 429)。

待つたびに、どの URL に 429 が来たか・どれだけ待つか・何回目かを 1 行で出す
(既定は stderr。`ClientBuilder::notifier` で差し替え、`quiet()` で消せる)。待つのは
`Clock::sleep` 経由。

### 5xx と通信エラー

`base_delay`(既定 500ms)から `multiplier`(既定 2.0)倍ずつ、`max_delay`(既定 30 秒)で
頭打ち。`jitter`(既定 true)のときは各待ちが「その半分〜全部」の範囲にばらける。
試行は `max_attempts`(既定 3)回まで。4xx(429 以外)は待たずに即 `Error::Api`。

### 401

`client.on_unauthorized(|client| ...)`(または `ClientBuilder::on_unauthorized`)のフックが
1 リクエストにつき 1 回だけ呼ばれ、そのあと元のリクエストがもう一度送られる。当てはまる
フックが無ければ 401 は `Error::Unauthorized` で呼び出し元に返る。同時に 401 になった
リクエストはログインを 1 回だけ共有し、残りはそれを待って新しい Cookie で送り直す。
次の 401 では再ログインしない:

- そのリクエストが Cookie を載せていなかった(Cookie 無しで 401 = セッション切れではない)
- フックの中から出たリクエストの 401(自分の答え)
- すでに 1 回再ログインした
- `Unauthorized::Caller` を選んだ(すべての 401 を呼び出し元が扱う)
- `on_unauthorized_for([...], hook)` のホストに当てはまらない 401

呼び出し元がログインを持つ場合は `ClientBuilder::unauthorized(Unauthorized::Caller)` を
使い、`Error::Unauthorized` を見てから自分でログインして送り直す。

### リクエスト間隔

`RequestInterval { min_interval }`(既定 `Duration::ZERO` = 無効)を `Client` に持たせると、
**同じ `Client`** からのリクエストの間を `min_interval` 以上あける。待つのは次の
リクエストの直前だけで(送信後に固定で sleep はしない)、遅いリクエストは間隔をすでに
消費している。記録は `Clock::now`(既定は `Instant::now`)の `Instant`。別の `Client` は
独立していて、同じプロセスでも互いに待たない。リトライも 1 リクエストとして間隔の対象。

### タイムアウト

全体のタイムアウトではなく、接続(`connect_timeout`、既定 30 秒)と読み書き
(`read_timeout`、既定 60 秒)に分かれている。大きなファイルのアップロードが「動き続けて
いるのに切られる」ことはない。`None` で無制限。

## 既定値

| 設定 | 既定 | 変え方 |
| --- | --- | --- |
| `base_url` | `https://api.vrchat.cloud/api/1`(`vrchat_toolkit_api::builder()`) | `vrchat_toolkit_api::builder().base_url(..)` / `ClientBuilder::base_url` |
| `User-Agent` | `vrchat-toolkit/<crate version>`(`vrchat_toolkit_api::builder()`)。`Client::builder()` は `reqwest-toolkit/<version>` | `ClientBuilder::user_agent(..)` |
| Cookie | なし | `ClientBuilder::cookie(..)` / `client.set_cookie(..)` |
| 共通ヘッダ | なし | `ClientBuilder::header(..)` / `client.set_header(..)` |
| `RetryPolicy::max_attempts` | 3 | `client.retry_mut().max_attempts = ..` |
| `RetryPolicy::base_delay` | 500 ms | 同上 |
| `RetryPolicy::max_delay` | 30 s | 同上 |
| `RetryPolicy::multiplier` | 2.0 | 同上 |
| `RetryPolicy::jitter` | true | 同上 |
| `RetryPolicy::rate_limit_wait` | 3600 s(0 で 429 即エラー) | 同上 |
| `RetryPolicy::rate_limit_tries` | 5 | 同上 |
| `RetryPolicy::retry_after_margin` | 5 s | 同上 |
| `RetryPolicy::retry_after_max` | 86400 s | 同上 |
| `RequestInterval::min_interval` | 0(無効) | `client.interval_mut().min_interval = ..` |
| `connect_timeout` | 30 s | `ClientBuilder::connect_timeout(Some(..))` |
| `read_timeout` | 60 s | `ClientBuilder::read_timeout(Some(..))` |
| 待ちのログ | stderr に 1 行 | `ClientBuilder::notifier(..)` / `quiet()` |
| `Clock` | `SystemClock`(実時間) | `ClientBuilder::clock(..)` |

`retry()` / `retry_mut()` / `interval()` / `interval_mut()` は `Client` に 1 つだけ持って
いるので、書き換えた内容は次のリクエストから効く(ポリシーはリクエストごとにコピーして使う)。

## テストのために時間を差し替える

`Clock` を実装したものを `ClientBuilder::clock(..)` に渡すと、待ちはすべてそこを通る。
テストでは実時間を待たずに「どれだけ待ったか」を検証できる:

```rust
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use vrchat_toolkit_api::Clock;

struct FakeClock { base: Instant, elapsed: Mutex<Duration>, sleeps: Mutex<Vec<Duration>> }

impl Clock for FakeClock {
    fn now(&self) -> Instant { self.base + *self.elapsed.lock().unwrap() }
    fn sleep(&self, d: Duration) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        let elapsed = self.elapsed.clone();
        let sleeps = self.sleeps.clone();
        Box::pin(async move {
            *elapsed.lock().unwrap() += d;
            sleeps.lock().unwrap().push(d);
        })
    }
}
```

クライアント本体のテスト(偽サーバ相手の 429 / 5xx / 401 / origin の検証)は
`reqwest-toolkit` の `tests/http.rs` にあり、この crate の `src/lib.rs` の単体テストは
VRChat の既定値(`builder()` のベース URL と `User-Agent`)だけを見ている。

## HTTP の依存: `reqwest`(rustls、非同期、`reqwest-toolkit` 経由)

**`reqwest` 0.12(default features を外し `rustls-tls`、`http2`、`charset`)** を
`reqwest-toolkit` が使う。

- この土台を使うのは GUI と CLI で、どちらも `tokio` のランタイムで動く。待ちを async にすると、
  呼び出し側のスレッドを塞がない。
- rustls なので OpenSSL(ビルド環境依存)を持ち込まない。
- リダイレクトは追わない(`Policy::none()`)。接続と読みのタイムアウトはビルダで設定し、
  リクエスト単位の上限は `.timeout()` で上書きする。
- ステータスはエラーにしない(`error_for_status` を呼ばない)ので、429 / 401 / 5xx をそのまま
  自分で扱える。

待機は `Clock` を通す(`SystemClock` は `tokio::time::sleep`)。

## 制限

- 実 API は叩いていない(トークンも無い)。再試行や 401 の数値は `reqwest-toolkit` が
  偽サーバ相手に測っている。
- アップロード(S3 への PUT など)の手順そのものはまだ無い。Cookie と共通ヘッダを別ホストに
  送らない作りにはしてある。
- ページングや JSON の型は持たない(`Response::json::<T>()` で呼び出し側が決める)。
