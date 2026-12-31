<p align="center">
  <img src="docs/images/folio/header.svg" width="100%" alt="Folio for macOS">
</p>
<p align="center">
  <strong>Бесплатный двухпанельный файловый менеджер для macOS с открытым кодом.</strong><br>
  Откройте две папки рядом, найдите файлы по всему проекту и перенесите их за один раз.
</p>
<p align="center">
  <a href="https://github.com/HapochkaV/Folio/releases/latest"><strong>Скачать для Apple silicon ↓</strong></a> &nbsp; · &nbsp;
  <a href="#облачные-аккаунты">Облака</a> &nbsp; · &nbsp;
  <a href="#установка">Установка</a> &nbsp; · &nbsp;
  <a href="README.md">English</a> &nbsp; · &nbsp;
  <a href="#проект-и-лицензия">На основе Arke</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/panes-dark.png">
  <img src="docs/images/folio/panes-light.png" width="100%" alt="В Folio слева открыта папка Prints с девятью иллюстрациями, справа виден список файлов в Exports">
</picture>

## Почему Folio?

Представьте, что вы готовите плакаты к печати. Пока выбираете следующую иллюстрацию, удобно видеть, какие уже попали в папку для отправки.

1. **Объедините две вкладки.** Перетащите одну вкладку в центр другой. Слева в **Prints** оставьте крупные миниатюры, справа в **Exports** выберите компактный список. Чтобы просто поменять порядок вкладок, перетащите вкладку к краю соседней.
2. **Соберите заказ.** Добавьте на «Полку» плакаты из разных папок и таблицу с размерами. Теперь их можно скопировать или переместить за один раз.
3. **Сохраните рабочую область.** Дайте набору вкладок имя. Завтра вы сможете открыть те же папки рядом, как на снимке.

<table>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/photos-dark.png">
        <img src="docs/images/folio/photos-light.png" width="100%" alt="Сетка иллюстраций в режиме Photos с выбором даты за ноябрь 2026 года">
      </picture>
      <br><strong>Галерея по датам</strong><br>
      В режиме «Фото» изображения сохраняют свои пропорции. Отсортируйте их по дате, чтобы переходить к нужному периоду по шкале времени.
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/archive-dark.png">
        <img src="docs/images/folio/archive-light.png" width="100%" alt="Предпросмотр Eclipse Proof.png внутри архива Proofs.zip">
      </picture>
      <br><strong>Просмотр ZIP</strong><br>
      Выберите «Открыть как папку» и нажмите на картинку в архиве. Её можно рассмотреть, не распаковывая весь ZIP.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/workspaces-dark.png">
        <img src="docs/images/folio/workspaces-light.png" width="100%" alt="Три сохранённые рабочие области. В Poster studio три вкладки и четыре панели">
      </picture>
      <br><strong>Рабочие области</strong><br>
      Сохраните вкладки и пары панелей под одним именем. При открытии рабочей области Folio заменит текущие вкладки, а закреплённые оставит на месте.
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/layout-dark.png">
        <img src="docs/images/folio/layout-light.png" width="100%" alt="Редактор интерфейса с тремя вариантами размещения вкладок и областью для скрытия кнопок">
      </picture>
      <br><strong>Настройка интерфейса</strong><br>
      Разместите вкладки сбоку, в заголовке окна или отдельной строкой. Перетащите кнопки на панели инструментов в удобном порядке, а лишние скройте.
    </td>
  </tr>
</table>

## Облачные аккаунты

Откройте **Google Drive** в одной панели, а папку на Mac в другой. Копируйте файлы в обе стороны прямо в Folio. В боковой панели появятся только подключённые сервисы.

1. Откройте **Настройки → Боковая панель и главная страница → Облачные аккаунты**.
2. Нажмите **Подключить** рядом с **Google Drive**, **OneDrive** или **Dropbox**. В браузере выберите аккаунт и проверьте, какие разрешения запрашивает [rclone](https://rclone.org/). Для **iCloud Drive** включите синхронизацию в настройках macOS и нажмите **Подключить** в Folio.
3. Откройте нужный сервис в разделе **Mac**.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/cloud-drive-dark.png">
  <img src="docs/images/folio/cloud-drive-light.png" width="100%" alt="Google Drive подключён и появился в разделе Mac. Остальные сервисы доступны в настройках.">
</picture>

<details>
<summary>Как выглядит выбор сервиса до подключения</summary>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/cloud-start-dark.png">
  <img src="docs/images/folio/cloud-start-light.png" width="100%" alt="В настройках Folio доступны кнопки Connect для iCloud Drive, Google Drive, OneDrive и Dropbox">
</picture>

</details>

**Обновляетесь с 0.1.3?** Если вы уже добавляли папку синхронизации, нажмите **Отключить** рядом с ней, затем **Подключить**, чтобы войти в аккаунт. Файлы сохранятся. [Подробнее о доступе и передаче файлов](docs/CLOUD.md)

## Поиск по проекту

Нажмите <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>F</kbd>, чтобы искать в папке и её подпапках. На снимке по запросу `poster` нашлись девять иллюстраций из трёх коллекций. В столбце **Location** видно, где лежит каждый файл. Выберите строку, чтобы рассмотреть изображение справа, пока весь список остаётся перед глазами.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/search-dark.png">
  <img src="docs/images/folio/search-light.png" width="100%" alt="Результаты поиска poster в папках Alpine, Seaside и Celestial, предпросмотр Lagoon Poster.png и три файла на «Полке»">
</picture>

Попробуйте запрос `poster type:image size:<1mb dm:2026`. Он найдёт изображения со словом «poster» в имени, размером меньше 1 МБ и с датой изменения в 2026 году. Чтобы расширить поиск, уберите любой из фильтров.

По моим ощущениям, поиск в Folio такой же быстрый, как в Arke. Сравнительных замеров с Arke или Finder я не проводил.

## Folio и Finder

Folio можно использовать вместе с Finder. После установки папки по умолчанию открываются как прежде.

| Задача | Folio | Finder |
| --- | --- | --- |
| Держать две папки перед глазами | Объединить две вкладки в одном окне и выбрать вид для каждой панели. | Расположить рядом два [окна Finder](https://support.apple.com/en-mo/guide/mac-help/mchlp1032/mac). |
| Проверить содержимое ZIP | Открыть архив как папку и посмотреть картинку внутри. | При стандартных настройках двойной щелчок [распакует ZIP](https://support.apple.com/en-euro/guide/mac-help/mchlp2528/27/mac/27). |
| Переименовать группу файлов | Задать трём PNG общее имя и получить `Coast (1).png`, `Coast (2).png` и `Coast (3).png`. | При [групповом переименовании](https://support.apple.com/guide/mac-help/mchlp1144/mac) можно заменить часть имени, добавить текст или выбрать формат нумерации. |

<details>
<summary><strong>Жесты, сочетания клавиш и запуск программ на Mac</strong></summary>

| Действие | Как выполнить |
| --- | --- |
| Вернуться назад или перейти вперёд в активной панели | Смахните **тремя пальцами** влево для возврата назад или вправо для перехода вперёд. Два пальца служат для прокрутки. |
| Перейти к поиску | <kbd>⌘</kbd> <kbd>F</kbd> |
| Ввести путь к папке | <kbd>⌘</kbd> <kbd>L</kbd> |
| Посмотреть свойства файла | <kbd>⌘</kbd> <kbd>I</kbd> или правый клик → **Свойства** |
| Запустить приложение | Откройте **Программы** на боковой панели и дважды нажмите на значок приложения. |

</details>

<details>
<summary><strong>15 языков интерфейса</strong></summary>

English · Deutsch · Español · Français · Italiano · Polski · Português (Brasil) · Русский · Українська · Tiếng Việt · ภาษาไทย · 한국어 · 日本語 · 简体中文 · 繁體中文

На всех снимках показан английский интерфейс.

</details>

## Даты и обновления

- В разделе **Настройки → Просмотр → Формат даты** выберите краткий вид (`Сегодня 12:44`, `Вчера 19:30`, `15.03.26`) или полный (`15.03.2026 19:30`).
- В разделе **О программе** нажмите **Проверить сейчас**. Для новой стабильной версии Folio предложит скачать ZIP и проверит SHA-256 по данным GitHub. Нажмите **Показать в папке**, завершите Folio, распакуйте архив и замените Folio.app в «Программах». С версии 0.1.2 нужно один раз обновиться вручную.

[История выпусков](CHANGELOG.md) · [Сообщить об ошибке или предложить идею](https://github.com/HapochkaV/Folio/issues/new/choose) · [Изменения из Arke](docs/UPSTREAM_SYNC.md)

## Установка

1. Скачайте **Folio-0.1.4-macOS-arm64.zip** со [страницы релиза](https://github.com/HapochkaV/Folio/releases/tag/0.1.4).
2. Распакуйте архив и перенесите **Folio.app** в папку **Программы**.
3. На Mac с **Apple silicon** откройте **Folio.app** из папки **«Программы»**.

### Если Apple не удалось проверить Folio

У Folio 0.1.4 локальная подпись. Сборка не проходила нотариализацию Apple. Инструкция подходит только для предупреждения о том, что Apple не удалось подтвердить отсутствие вредоносного ПО в Folio.

**Если macOS сообщает, что приложение повреждено или навредит Mac, не открывайте его.** [Чем отличаются предупреждения Apple](https://support.apple.com/ru-ru/102445).

1. Нажмите **«Готово»**. Продолжайте, только если доверяете источнику и контрольная сумма SHA-256 архива совпадает с указанной на странице релиза.
2. Перейдите в **меню Apple → Системные настройки → Конфиденциальность и безопасность**. Внизу в разделе **«Безопасность»** найдите **Folio.app**.
3. Рядом с Folio нажмите **«Открыть» → «Всё равно открыть»**. При необходимости подтвердите действие паролем или Touch ID. Исключение действует только для Folio.

**Кнопки нет?** Ещё раз попробуйте открыть Folio из папки «Программы» и вернитесь в настройки. [По данным Apple, кнопка доступна около часа](https://support.apple.com/ru-ru/guide/mac-help/mh40616/mac) после попытки запуска.

<details>
<summary><strong>Как проверить архив в Терминале</strong></summary>

Если архив лежит в «Загрузках» под исходным именем, выполните команду ниже. Сверьте все 64 символа с [контрольной суммой релиза](https://github.com/HapochkaV/Folio/releases/tag/0.1.4).

```sh
shasum -a 256 "$HOME/Downloads/Folio-0.1.4-macOS-arm64.zip"
```

</details>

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

В основе Folio лежит [Koimsurai/Arke](https://github.com/Koimsurai/Arke/tree/5336b7c2c0c8b4e9ecea9019e949df6c61feb747) версии 0.14.0. Arke © 2026 Koimsurai. От исходного проекта на Rust и GPUI Folio унаследовал просмотр файлов, поиск, «Полку» и рабочие области.

[HapochkaV](https://github.com/HapochkaV) независимо развивает версию для macOS. В ней появились навигация тремя пальцами по истории, значки приложений и возможность объединить две открытые вкладки перетаскиванием. Folio не является официальным выпуском Arke.

Folio распространяется по [GNU AGPL только версии 3](LICENSE) без гарантий. Сохранены [уведомление об авторстве](NOTICE), [сведения о сторонних материалах](THIRD_PARTY_NOTICES.md) и [лицензии зависимостей](THIRD_PARTY_LICENSES.md).
