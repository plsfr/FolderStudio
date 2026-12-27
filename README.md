<div align="center">
  <img src="public/app.png" width="104" alt="Folder Studio icon">
  <h1>Folder Studio</h1>
  <p>Customize folder colors and icons in Windows File Explorer.</p>
  <p>
    <img src="assets/badges/rust.png" height="30" alt="Rust">
    <img src="assets/badges/typescript.png" height="30" alt="TypeScript">
    <img src="assets/badges/javascript.png" height="30" alt="JavaScript">
    <img src="assets/badges/html5.png" height="30" alt="HTML">
    <img src="assets/badges/css.png" height="30" alt="CSS">
  </p>
  <p><strong><a href="https://github.com/plsfr/FolderStudio/releases/latest/download/FolderStudio.exe">Download Folder Studio for Windows</a></strong> · <a href="https://github.com/plsfr/FolderStudio/releases">All releases</a></p>
  <p>Windows 10 &amp; 11 · x64 · Portable</p>
</div>

16,954 offline symbols · 45 categories · Numbers 0–1000 · English / Русский

## Getting started

1. **Download and run** `FolderStudio.exe`. No installation is needed. The app requires [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/).
2. **Click the folder bar** to open the Windows folder picker, or drop a folder into the window. Choose one folder at a time; the picker remembers your last location.
3. **Pick a color and an icon.** Search the built-in collection by name or category.
4. **Click Apply** to update File Explorer. After success, the selection clears so you can choose the next folder. Your color and symbol settings stay in place.

Use the **EN / RU** selector in the top-right corner to change language. English is selected on first launch.

Choose **Nunito**, **Rubik** or **Manrope** in Settings. Your last appearance and font are saved automatically.

Reselect a folder to change it again, use **Undo** to reverse its last change or **Restore** to bring back its original appearance. You can also reopen a folder from **History**.

**System folders require administrator access.** For the most reliable experience, we recommend always starting Folder Studio with **Run as administrator**. When started normally, the app can request Windows UAC approval for a folder operation that needs elevated rights.

The preview stays visible while you scroll through the color and symbol controls.

<details>
<summary><strong>For developers</strong></summary>

### Build on Windows

Folder Studio uses Tauri 2, Rust, React and Vite. The Rust backend renders ICO files and updates `desktop.ini` through the Windows Shell.

Administrator operations run in a separate process of the same executable, restricted to typed folder appearance requests for the same Windows account. Requests are checked against their checksum. An operation lock protects the history and recovery journal across processes. Windows ACLs and ownership are preserved. Windows can still refuse access to resources that require permissions beyond administrator access.

Install Node.js 22.24+, stable Rust for `x86_64-pc-windows-msvc`, Visual Studio Build Tools with C++ and the Windows SDK, and WebView2 Runtime.

```powershell
npm ci
npm run build
cargo build --manifest-path src-tauri/Cargo.toml --release --features custom-protocol
```

The portable binary is at `src-tauri/target/release/FolderStudio.exe`. Use the MSVC target to link the WebView2 loader into the executable.

- **Development** — `npm run tauri dev`
- **Tests** — `npm test` and `cargo test --manifest-path src-tauri/Cargo.toml --release --features custom-protocol`
- **Icon catalog** — `npm run icons` rebuilds the offline index. Text symbols use scripts/generate-symbols.py with Python fonttools and the original Nunito and Noto Sans JP variable files.
- **Local data** — `%LOCALAPPDATA%\FolderStudio` stores settings, backups and generated icons. Restore folders before removing this directory.

<details>
<summary>Icon licenses and credits</summary>

- Phosphor and Fluent UI System Icons — MIT
- Material Design Icons and Remix Icon 4.6.0 — Apache 2.0
- Font Awesome Free Solid by [Fonticons, Inc.](https://fontawesome.com/) — [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)
- Nunito, Rubik, Manrope and Noto Sans JP — SIL Open Font License 1.1. Text symbols are converted to paths.
- Russian icon labels use FreeDict+WikDict (Wiktionary contributors and Karl Bartel), adapted under CC BY-SA 4.0. See assets/licenses/Dictionary-NOTICE.txt.
- Simple Icons — CC0. Brand marks belong to their respective owners.

Icons are normalized, scaled and recolored. See the [credits](assets/licenses/NOTICE.txt) and [license texts](assets/licenses/).

</details>
</details>

---

<details>
<summary><strong>Русская версия</strong></summary>

## Folder Studio

Меняйте цвета и значки папок в Проводнике Windows.

16 954 значка · 45 категорий · Числа 0–1000 · English / Русский

**[Скачать Folder Studio для Windows](https://github.com/plsfr/FolderStudio/releases/latest/download/FolderStudio.exe)** · [Все версии](https://github.com/plsfr/FolderStudio/releases)

Windows 10 и 11 · x64 · Переносимая версия

### Как пользоваться

1. **Скачайте и запустите** `FolderStudio.exe`. Установка приложения не нужна. Для работы требуется [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/).
2. **Нажмите на строку папки**, чтобы открыть Проводник, или перетащите папку в окно. Выбирается одна папка; последнее расположение запоминается.
3. **Выберите цвет и значок.** Найдите значок во встроенном каталоге по названию или категории.
4. **Нажмите «Применить»**, чтобы обновить вид папки в Проводнике. После успешного применения выбор очистится для следующей папки. Цвет и параметры значка сохранятся.

Переключатель **EN / RU** в правом верхнем углу меняет язык приложения. При первом запуске выбран английский.

В настройках можно выбрать **Nunito**, **Rubik** или **Manrope**. Последнее оформление и выбранный шрифт сохраняются автоматически.

Повторно выберите папку, чтобы изменить её снова. **«Отменить»** возвращает её предыдущее оформление, **«Восстановить»** — исходный вид. Открыть папку для редактирования можно и через **«Историю»**.

**Для изменения системных папок нужны права администратора.** Для стабильной работы рекомендуем всегда запускать Folder Studio через **«Запуск от имени администратора»**. При обычном запуске приложение может запросить подтверждение UAC для операции, требующей дополнительных прав.

Предпросмотр остаётся на экране при прокрутке настроек цвета и значка.

<details>
<summary><strong>Для разработчиков</strong></summary>

### Сборка под Windows

Folder Studio использует Tauri 2, Rust, React и Vite. Код на Rust создаёт ICO и обновляет `desktop.ini` через Windows Shell.

Операции с правами администратора выполняются отдельным процессом того же EXE для той же учётной записи Windows. Проверяются тип запроса и его контрольная сумма. Межпроцессная блокировка защищает историю и журнал восстановления. Права доступа ACL и владелец папок сохраняются. Windows может отказать в доступе к ресурсам, для которых недостаточно прав администратора.

Установите Node.js 22.24+, стабильный Rust для `x86_64-pc-windows-msvc`, Visual Studio Build Tools с C++ и Windows SDK, а также WebView2 Runtime.

```powershell
npm ci
npm run build
cargo build --manifest-path src-tauri/Cargo.toml --release --features custom-protocol
```

Готовый файл находится в `src-tauri/target/release/FolderStudio.exe`. Сборка под MSVC встраивает загрузчик WebView2 в EXE.

- **Режим разработки** — `npm run tauri dev`
- **Тесты** — `npm test` и `cargo test --manifest-path src-tauri/Cargo.toml --release --features custom-protocol`
- **Каталог значков** — команда `npm run icons` пересобирает локальный индекс. Текстовые символы создаются через scripts/generate-symbols.py с Python fonttools из исходных вариативных шрифтов Nunito и Noto Sans JP.
- **Данные** — в `%LOCALAPPDATA%\FolderStudio` хранятся настройки, резервные копии и созданные значки. Перед удалением этой папки восстановите исходный вид папок.

<details>
<summary>Лицензии и авторы значков</summary>

- Phosphor и Fluent UI System Icons — MIT
- Material Design Icons и Remix Icon 4.6.0 — Apache 2.0
- Font Awesome Free Solid от [Fonticons, Inc.](https://fontawesome.com/) — [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)
- Nunito, Rubik, Manrope и Noto Sans JP — SIL Open Font License 1.1. Текстовые символы преобразованы в контуры.
- Русские названия значков адаптированы из FreeDict+WikDict (авторы Викисловаря и Karl Bartel) по CC BY-SA 4.0. Уведомление находится в assets/licenses/Dictionary-NOTICE.txt.
- Simple Icons — CC0. Права на товарные знаки принадлежат их владельцам.

Значки нормализованы, масштабированы и перекрашены. Подробнее в [списке авторов](assets/licenses/NOTICE.txt) и [текстах лицензий](assets/licenses/).

</details>
</details>
</details>
