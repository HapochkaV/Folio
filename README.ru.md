<p align="center">
  <img src="docs/images/folio/header.svg" width="100%" alt="Folio for macOS">
</p>
<p align="center">
  <strong>Бесплатный двухпанельный файловый менеджер для macOS с открытым кодом.</strong><br>
  Откройте две папки рядом, найдите файлы по всему проекту и перенесите их за один раз.
</p>
<p align="center">
  <a href="https://github.com/HapochkaV/Folio/releases/latest"><strong>Скачать для Apple silicon ↓</strong></a> &nbsp; · &nbsp;
  <a href="#установка">Установка</a> &nbsp; · &nbsp;
  <a href="README.md">English</a> &nbsp; · &nbsp;
  <a href="#проект-и-лицензия">На основе Arke</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/panes-dark.png">
  <img src="docs/images/folio/panes-light.png" width="100%" alt="В Folio слева открыта папка Prints с девятью иллюстрациями, справа виден список файлов в Exports">
</picture>

## Две папки в одном окне

Когда я собираю материалы для проекта, справа держу открытой папку **Exports**, а слева выбираю иллюстрации. Для исходников мне удобны крупные миниатюры, для готовых файлов — компактный список.

- **Объединяйте вкладки.** Перетащите вкладку с папкой в центр другой вкладки. Если нужно поменять их местами, тяните к краю. При выходе из режима двух панелей обе вкладки вернутся.
- **Собирайте файлы на «Полке».** Отложите нужные файлы из разных папок, откройте папку назначения и скопируйте или переместите всё сразу.
- **Сохраняйте рабочие пространства.** Дайте набору вкладок имя, чтобы открыть их вместе, когда вернётесь к проекту.

## Поиск с предпросмотром

Нажмите <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>F</kbd>, чтобы искать в папке и всех её подпапках. На снимке по запросу `poster` нашлись девять иллюстраций из трёх коллекций. В столбце **Location** видно, где лежит каждый файл. Выберите строку, чтобы рассмотреть изображение справа.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/search-dark.png">
  <img src="docs/images/folio/search-light.png" width="100%" alt="Результаты поиска poster в папках Alpine, Seaside и Celestial, предпросмотр Lagoon Poster.png и три файла на «Полке»">
</picture>

По моим ощущениям, поиск в Folio такой же быстрый, как в Arke. Замеров скорости и сравнительных тестов с Arke или Finder я не проводил.

## Управление на Mac

| Действие | Как выполнить |
| --- | --- |
| Вернуться назад или перейти вперёд в активной панели | Смахните **тремя пальцами** вправо или влево. Два пальца служат для прокрутки. |
| Перейти к поиску | <kbd>⌘</kbd> <kbd>F</kbd> |
| Ввести путь к папке | <kbd>⌘</kbd> <kbd>L</kbd> |
| Посмотреть свойства файла | <kbd>⌘</kbd> <kbd>I</kbd> или правый клик → **Свойства** |
| Запустить приложение | Откройте **Программы** на боковой панели и дважды нажмите на значок приложения. |

В Folio сохранены все 15 языков интерфейса Arke. Folio можно использовать вместе с Finder. На снимках показан английский интерфейс.

## Установка

1. Скачайте **Folio-0.1.1-macOS-arm64.zip** со [страницы релиза](https://github.com/HapochkaV/Folio/releases/tag/0.1.1).
2. Распакуйте архив и перенесите **Folio.app** в папку **Программы**.

Сборка предназначена для Mac с **Apple silicon**. Подпись локальная, без нотариализации Apple. macOS может заблокировать первый запуск. На странице релиза указана контрольная сумма SHA-256.

<details>
<summary><strong>Сборка из исходников</strong></summary>

Для сборки использовались Xcode 27.2 и Rust 1.100.0 на Mac с Apple silicon.

```sh
git clone https://github.com/HapochkaV/Folio.git
cd Folio
CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 ./packaging/macos/bundle.sh --release
open target/Folio.app
```

</details>

<details>
<summary><strong>Ограничения текущей версии</strong></summary>

macOS может ограничить доступ к Корзине. С вашего разрешения Folio может запросить у Finder список её содержимого для чтения. В этой версии нет индексации всего диска, автоматических обновлений и установки приложений с правами администратора.

</details>

## Проект и лицензия

В основе Folio — [Koimsurai/Arke](https://github.com/Koimsurai/Arke/tree/5336b7c2c0c8b4e9ecea9019e949df6c61feb747) версии 0.14.0. Arke © 2026 Koimsurai. [HapochkaV](https://github.com/HapochkaV) развивает порт самостоятельно. Это неофициальная версия Arke.

Folio распространяется по [GNU AGPL только версии 3](LICENSE) без гарантий. Сохранены [уведомление об авторстве](NOTICE), [сведения о сторонних материалах](THIRD_PARTY_NOTICES.md) и [лицензии зависимостей](THIRD_PARTY_LICENSES.md).
