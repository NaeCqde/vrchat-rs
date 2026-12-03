# vrchat-api

VRChat の REST API(`https://api.vrchat.cloud/api/1`)を叩くための土台。ライブラリのみで、
コマンドは持たない(`vrchat` のサブコマンドは増やしていない)。

持っているのは HTTP の薄い層だけ:

- 1 つの `Client` = 1 セッション(`auth` Cookie と `X-...` の SDK ヘッダを保持)
- 429 の待ち直し、5xx / 通信エラーの指数バックオフ、401 での再ログインのフック
- `Client` インスタンスごとのリクエスト間隔
- 時間(`Clock`)を差し替えられるので、テストは実時間を待たずに待ち時間を測れる

## 使い方

```rust
use vrchat_api::{Client, Error};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Error> {
    let mut client = Client::builder()
        .user_agent("my-app/1.0")
        .cookie("auth=...")                                  // ログインで得た Cookie
        .sdk_header("X-Platform", "standalonewindows")
        .sdk_header("X-Client-Version", "1.0.0")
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
そのまま使われる。Cookie と SDK ヘッダは API と同じ origin(スキームとホスト・ポート)にだけ
送り、別ホスト(アップロード先など)や `https` から `http` へのダウングレードには送らない。
リダイレクトは追わない(3xx は `Error::Api`)。追うと SDK ヘッダが転送先へ漏れるため。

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

`client.on_unauthorized(|client| ...)` のフックが 1 リクエストにつき 1 回だけ呼ばれ、
そのあと元のリクエストがもう一度送られる。フックが無ければ 401 はそのまま
`Error::Api`。次の 401 では再ログインしない:

- そのリクエストが Cookie を載せていなかった(Cookie 無しで 401 = セッション切れではない)
- フックの中から出たリクエストの 401(自分の答え)
- すでに 1 回再ログインした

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
| `base_url` | `https://api.vrchat.cloud/api/1` | `Client::builder().base_url(..)` |
| `User-Agent` | `vrchat-api/<crate version>` | `Client::builder().user_agent(..)` |
| Cookie | なし | `Client::builder().cookie(..)` / `client.set_cookie(..)` |
| SDK ヘッダ | なし | `Client::builder().sdk_header(..)` / `client.set_sdk_header(..)` |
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
| `connect_timeout` | 30 s | `Client::builder().connect_timeout(Some(..))` |
| `read_timeout` | 60 s | `Client::builder().read_timeout(Some(..))` |
| 待ちのログ | stderr に 1 行 | `ClientBuilder::notifier(..)` / `quiet()` |
| `Clock` | `SystemClock`(実時間) | `Client::builder().clock(..)` |

`retry()` / `retry_mut()` / `interval()` / `interval_mut()` は `Client` に 1 つだけ持って
いるので、書き換えた内容は次のリクエストから効く(ポリシーはリクエストごとにコピーして使う)。

## テストのために時間を差し替える

`Clock` を実装したものを `Client::builder().clock(..)` に渡すと、待ちはすべてそこを通る。
テストでは実時間を待たずに「どれだけ待ったか」を検証できる:

```rust
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use vrchat_api::Clock;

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

この crate の `tests/http.rs` は、`127.0.0.1` の `TcpListener` で偽の VRChat を立て、この
`Clock` で待ち時間を測っている(外部ネットワークには出ない)。実測値:

| テスト | 測った待ち |
| --- | --- |
| 429 `Retry-After: 3` → 200 | 8 s を 1 回(3 + margin 5)、送信 2 回 |
| 429 ヘッダ無し → 200 | 3600 s を 1 回 |
| 429 が続く(`rate_limit_tries = 2`) | 3600 s を 2 回、送信 3 回でエラー |
| 429 が続く(`rate_limit_wait = 0`) | 待ち 0、送信 1 回でエラー |
| 500 → 500 → 200 | 100 ms, 200 ms(送信 3 回) |
| 500 が続く(`max_delay = 150 ms`) | 100 ms, 150 ms、送信 3 回でエラー |
| `min_interval = 200 ms` で 3 連続 | 送信時刻 0 ms, 200 ms, 400 ms |
| 401 → 200(フックあり) | フック 1 回、2 回目の Cookie が新しいもの |

## HTTP の依存: `reqwest`(rustls、非同期)

**`reqwest` 0.12(default features を外し `rustls-tls`、`http2`、`charset`)** を使う。

- この土台を使うのは GUI と CLI で、どちらも `tokio` のランタイムで動く。待ちを async にすると、
  呼び出し側のスレッドを塞がない。
- rustls なので OpenSSL(ビルド環境依存)を持ち込まない。
- リダイレクトは追わない(`Policy::none()`)。接続と読みのタイムアウトはビルダで設定し、
  リクエスト単位の上限は `.timeout()` で上書きする。
- ステータスはエラーにしない(`error_for_status` を呼ばない)ので、429 / 401 / 5xx をそのまま
  自分で扱える。

待機は `Clock` を通す(`SystemClock` は `tokio::time::sleep`)。テストは実時間を待たない。

## 制限

- 実 API は叩いていない(トークンも無い)。上の数値はすべて偽サーバ相手のテストで測った
  もの。
- アップロード(S3 への PUT など)の手順そのものはまだ無い。Cookie と SDK ヘッダを別ホストに
  送らない作りにはしてある。
- ページングや JSON の型は持たない(`Response::json::<T>()` で呼び出し側が決める)。
