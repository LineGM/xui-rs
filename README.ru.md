# xui-rs

Асинхронный Rust SDK для панели 3x-ui. [English README](README.md) · [Справочник API](https://docs.rs/xui-rs)

## Установка и первый запрос

Нужны Rust 1.88 или новее и панель 3x-ui v3.12.0. В существующий проект SDK
можно добавить командой `cargo add xui-rs@3`. Для нового проекта выполните
`cargo new xui-status`, перейдите в каталог `cd xui-status` и замените пустой
раздел зависимостей в `Cargo.toml` следующим блоком.

```toml
[dependencies]
xui-rs = "3"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Сохраните этот код в `src/main.rs`.

```rust
use xui_rs::Client;

fn required(name: &str) -> Result<String, String> {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("Set {name} to a non-empty value"))
}

#[tokio::main]
async fn main() -> Result<(), String> {
    let url = required("XUI_URL")?;
    let token = required("XUI_API_TOKEN")?;
    let client = Client::builder(url)
        .and_then(|builder| builder.bearer_token(token).build())
        .map_err(|error| error.kind().to_string())?;
    let status = client
        .server()
        .status()
        .await
        .map_err(|error| error.kind().to_string())?;
    println!("Panel reachable. CPU {:.1}%", status.cpu);
    Ok(())
}
```

Для чтения статуса достаточно токена **Monitor**. Укажите полный адрес
панели со всеми вложенными каталогами. Замените учебные значения в своей
сессии. Не сохраняйте настоящий токен в истории команд.

**Bash**

```bash
export XUI_URL='https://panel.example.com/my/panel/'
export XUI_API_TOKEN='replace-with-monitor-token'
```

**PowerShell**

```powershell
$env:XUI_URL = 'https://panel.example.com/my/panel/'
$env:XUI_API_TOKEN = 'replace-with-monitor-token'
```

В том же окне выполните `cargo run`. При успехе появится строка вроде
`Panel reachable. CPU 4.2%`. При `unauthorized` или `forbidden` проверьте
токен и [права](docs/authentication.md), при `http_status` проверьте путь.
Не публикуйте полный адрес, текст ошибки SDK, ссылки и токены.

## Примеры из репозитория

В корне репозитория выполните `cargo run --example api_token`. Примеры
сначала читают `XUI_URL`. Только при отсутствии этой переменной используется
старое имя `XUI_PANEL_URL`. Пустое значение вызывает ошибку. В программе
выше используются только `XUI_URL` и `XUI_API_TOKEN`. Файл
[.env.example](.env.example) служит памяткой. Локальный `.env` исключён из
Git в репозитории SDK. Автозагрузки нет. В своём проекте добавьте `.env`
в `.gitignore` самостоятельно.

| Имя после `cargo run --example` | Что настроить и чего ожидать |
|---|---|
| [create_client](examples/create_client.rs) | `XUI_CLIENT_EMAIL` и `XUI_INBOUND_IDS=7,9`. Квота 100 ГиБ и срок 30 суток. При `node_pending` дождитесь синхронизации, запись уже сохранена. |
| [renew_client](examples/renew_client.rs) | `XUI_CLIENT_EMAIL`. Продление сохранённого срока на 30 суток с повторным чтением состояния. |
| [subscription_links](examples/subscription_links.rs) | `XUI_SUB_ID`. Выводится количество ссылок. При нескольких владельцах проверка останавливается. |
| [remaining_traffic](examples/remaining_traffic.rs) | `XUI_CLIENT_EMAIL`. Остаток за текущий период в байтах или `Unlimited`. |
| [panel_status](examples/panel_status.rs) | Для двух независимых панелей задайте `XUI_PANEL_COUNT=2`, `XUI_URL_2` и `XUI_API_TOKEN_2`. До трёх запросов одновременно, по пять секунд на панель. Для нод одной панели используйте [nodes()](docs/nodes.md). |

Для клиентских операций с чтением записей и продлением нужен **Admin**.
Для создания также подходит **NodeSync**. По умолчанию создание и продление
не записывают данные. После проверки адреса и выбранных клиентов для записи
добавьте `-- --apply` к команде, например
`cargo run --example create_client -- --apply`.

В этой ветке для точечного изменения квоты используйте
`ClientPatch::default().try_with_quota_gib(100)?` и `clients().patch(...)`.
Полный `update` отправляет и значения по умолчанию. Поле `total_gb` хранит
байты, `expiry_time` хранит миллисекунды Unix. Ноль снимает ограничение.
`try_with_expiry_days` отсчитывает сутки по 24 часа от текущего момента,
а `bulk_adjust` меняет сохранённый срок.

После первого HTTP 403 при записи с cookie и CSRF диспетчер сбрасывает
токен и при успешном обновлении однократно повторяет запрос без выяснения
причины отказа. Штатная проверка CSRF предшествует обработчику, но прокси
может вернуть 403 уже после записи. Гарантии однократного выполнения нет.
Для bearer API такого повтора нет. Таймауты, сетевые ошибки, 429, 5xx,
ошибки чтения, декодирования и ошибки в теле ответа повтор не вызывают.
После неопределённого результата проверьте состояние. Один клиент может
попасть и в `adjusted`, и в `skipped`. [Подробнее о восстановлении](docs/clients.md#bulk-adjustment-retries-and-partial-results).

## Совместимость и документация

| xui-rs | 3x-ui |
|---|---|
| 3.0.x | 3.12.0 |
| 2.0.x | 3.8.5 |
| 1.0.x | 3.7.0 |

[Миграция с 2.x](docs/upgrading-3.12.0.md) · [Клиенты](docs/clients.md) ·
[Xray](docs/inbounds.md) · [Подписки](docs/subscriptions.md) ·
[Ошибки](docs/errors.md) · [События](docs/events.md) ·
[Сборка](docs/cargo-features.md) · [Интеграционные тесты](docs/live-testing.md)
