use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use crate::GameKind;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Zh,
    #[serde(rename = "zh-tw")]
    ZhTw,
    En,
    Ru,
    Ja,
    De,
    Es,
}

impl Language {
    pub const ALL: [Self; 7] = [
        Self::Zh,
        Self::ZhTw,
        Self::En,
        Self::Ru,
        Self::Ja,
        Self::De,
        Self::Es,
    ];

    pub fn default_for_system() -> Self {
        if let Some(locale) = windows_locale() {
            let locale = locale.to_ascii_lowercase();
            if locale.starts_with("zh-tw")
                || locale.starts_with("zh-hk")
                || locale.starts_with("zh-mo")
            {
                return Self::ZhTw;
            }
            if locale.starts_with("ru") {
                return Self::Ru;
            }
            if locale.starts_with("ja") {
                return Self::Ja;
            }
            if locale.starts_with("de") {
                return Self::De;
            }
            if locale.starts_with("es") {
                return Self::Es;
            }
            if locale.starts_with("zh") {
                return Self::Zh;
            }
            return Self::En;
        }
        let locale = std::env::var("LANG")
            .or_else(|_| std::env::var("LC_ALL"))
            .unwrap_or_default()
            .to_ascii_lowercase();
        if locale.starts_with("zh_tw")
            || locale.starts_with("zh-tw")
            || locale.starts_with("zh_hk")
            || locale.starts_with("zh-hk")
        {
            Self::ZhTw
        } else if locale.starts_with("ru") {
            Self::Ru
        } else if locale.starts_with("ja") {
            Self::Ja
        } else if locale.starts_with("de") {
            Self::De
        } else if locale.starts_with("es") {
            Self::Es
        } else if locale.starts_with("zh") {
            Self::Zh
        } else {
            // Chinese remains the product default on Windows, where LANG is
            // commonly absent even on localized installations.
            Self::Zh
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Self::Zh => "简体中文",
            Self::ZhTw => "繁體中文",
            Self::En => "English",
            Self::Ru => "Русский",
            Self::Ja => "日本語",
            Self::De => "Deutsch",
            Self::Es => "Español",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Zh => "澪刻 Steam → GameCenter 客户端转换工具",
            Self::ZhTw => "澪刻 Steam → GameCenter 客戶端轉換工具",
            Self::En => "LocalizedKorabli Steam → GameCenter Client Converter",
            Self::Ru => "LocalizedKorabli Конвертер клиента Steam → GameCenter",
            Self::Ja => "澪刻 Steam → GameCenter クライアント変換ツール",
            Self::De => "LocalizedKorabli Steam → GameCenter Client-Konverter",
            Self::Es => "LocalizedKorabli Conversor de cliente Steam → GameCenter",
        }
    }

    pub fn error(self) -> &'static str {
        match self {
            Self::Zh => "错误",
            Self::ZhTw => "錯誤",
            Self::En => "Error",
            Self::Ru => "Ошибка",
            Self::Ja => "エラー",
            Self::De => "Fehler",
            Self::Es => "Error",
        }
    }

    pub fn press_enter(self) -> &'static str {
        match self {
            Self::Zh => "按回车键退出...",
            Self::ZhTw => "按 Enter 鍵結束...",
            Self::En => "Press Enter to exit...",
            Self::Ru => "Нажмите Enter для выхода...",
            Self::Ja => "Enter キーを押して終了...",
            Self::De => "Zum Beenden Enter drücken...",
            Self::Es => "Pulsa Enter para salir...",
        }
    }
}

#[cfg(windows)]
fn windows_locale() -> Option<String> {
    use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;

    let mut buffer = [0u16; 85];
    // SAFETY: `buffer` is writable for the supplied length and remains alive
    // for the duration of the Windows API call.
    let length = unsafe { GetUserDefaultLocaleName(buffer.as_mut_ptr(), buffer.len() as i32) };
    if length <= 1 {
        return None;
    }
    String::from_utf16(&buffer[..length as usize - 1]).ok()
}

#[cfg(not(windows))]
fn windows_locale() -> Option<String> {
    None
}

#[derive(Clone, Copy)]
pub struct Text {
    pub language: Language,
}

impl Text {
    pub fn new(language: Language) -> Self {
        Self { language }
    }

    pub fn choose_language(self) -> &'static str {
        match self.language {
            Language::Zh => "选择语言",
            Language::ZhTw => "選擇語言",
            Language::En => "Choose language",
            Language::Ru => "Выберите язык",
            Language::Ja => "言語を選択",
            Language::De => "Sprache wählen",
            Language::Es => "Elegir idioma",
        }
    }

    pub fn choose_action(self) -> &'static str {
        match self.language {
            Language::Zh => "选择操作",
            Language::ZhTw => "選擇操作",
            Language::En => "Choose an action",
            Language::Ru => "Выберите действие",
            Language::Ja => "操作を選択",
            Language::De => "Aktion wählen",
            Language::Es => "Elegir una acción",
        }
    }

    pub fn convert(self) -> &'static str {
        match self.language {
            Language::Zh => "转换 Steam 客户端",
            Language::ZhTw => "轉換 Steam 客戶端",
            Language::En => "Convert a Steam client",
            Language::Ru => "Конвертировать клиент Steam",
            Language::Ja => "Steam クライアントを変換",
            Language::De => "Steam-Client konvertieren",
            Language::Es => "Convertir un cliente de Steam",
        }
    }

    pub fn restore(self) -> &'static str {
        match self.language {
            Language::Zh => "还原备份",
            Language::ZhTw => "還原備份",
            Language::En => "Restore a backup",
            Language::Ru => "Восстановить резервную копию",
            Language::Ja => "バックアップを復元",
            Language::De => "Sicherung wiederherstellen",
            Language::Es => "Restaurar una copia de seguridad",
        }
    }

    pub fn about(self) -> &'static str {
        match self.language {
            Language::Zh => "关于应用",
            Language::ZhTw => "關於應用程式",
            Language::En => "About",
            Language::Ru => "О приложении",
            Language::Ja => "このアプリについて",
            Language::De => "Über die Anwendung",
            Language::Es => "Acerca de la aplicación",
        }
    }

    pub fn version(self) -> &'static str {
        match self.language {
            Language::Zh => "版本",
            Language::ZhTw => "版本",
            Language::En => "Version",
            Language::Ru => "Версия",
            Language::Ja => "バージョン",
            Language::De => "Version",
            Language::Es => "Versión",
        }
    }

    pub fn github_repository(self) -> &'static str {
        match self.language {
            Language::Zh => "GitHub 仓库",
            Language::ZhTw => "GitHub 儲存庫",
            Language::En => "GitHub repository",
            Language::Ru => "Репозиторий GitHub",
            Language::Ja => "GitHub リポジトリ",
            Language::De => "GitHub-Repository",
            Language::Es => "Repositorio de GitHub",
        }
    }

    pub fn license(self) -> &'static str {
        match self.language {
            Language::Zh => "许可证",
            Language::ZhTw => "授權條款",
            Language::En => "License",
            Language::Ru => "Лицензия",
            Language::Ja => "ライセンス",
            Language::De => "Lizenz",
            Language::Es => "Licencia",
        }
    }

    pub fn game(self) -> &'static str {
        match self.language {
            Language::Zh => "游戏",
            Language::ZhTw => "遊戲",
            Language::En => "Game",
            Language::Ru => "Игра",
            Language::Ja => "ゲーム",
            Language::De => "Spiel",
            Language::Es => "Juego",
        }
    }

    pub fn instances(self, count: usize) -> String {
        match self.language {
            Language::Zh => format!("检测到 {count} 个 Steam 端实例"),
            Language::ZhTw => format!("偵測到 {count} 個 Steam 端執行個體"),
            Language::En => format!("{count} Steam client instance(s) detected"),
            Language::Ru => format!("Найдено экземпляров клиента Steam: {count}"),
            Language::Ja => format!("Steam クライアントのインスタンスを {count} 件検出"),
            Language::De => format!("{count} Steam-Client-Installation(en) erkannt"),
            Language::Es => format!("{count} instancia(s) del cliente de Steam detectada(s)"),
        }
    }

    pub fn manual_path(self) -> &'static str {
        match self.language {
            Language::Zh => "手动输入其他目录…",
            Language::ZhTw => "手動輸入其他目錄…",
            Language::En => "Enter another directory…",
            Language::Ru => "Ввести другой каталог…",
            Language::Ja => "別のディレクトリを入力…",
            Language::De => "Anderes Verzeichnis eingeben…",
            Language::Es => "Introducir otro directorio…",
        }
    }

    pub fn enter_path(self) -> &'static str {
        match self.language {
            Language::Zh => "输入 Steam 客户端目录",
            Language::ZhTw => "輸入 Steam 客戶端目錄",
            Language::En => "Enter the Steam client directory",
            Language::Ru => "Введите каталог клиента Steam",
            Language::Ja => "Steam クライアントのディレクトリを入力",
            Language::De => "Steam-Client-Verzeichnis eingeben",
            Language::Es => "Introduce el directorio del cliente de Steam",
        }
    }

    pub fn backups(self, count: usize) -> String {
        match self.language {
            Language::Zh => format!("找到 {count} 个备份"),
            Language::ZhTw => format!("找到 {count} 個備份"),
            Language::En => format!("{count} backup(s) found"),
            Language::Ru => format!("Найдено резервных копий: {count}"),
            Language::Ja => format!("バックアップを {count} 件検出"),
            Language::De => format!("{count} Sicherung(en) gefunden"),
            Language::Es => format!("{count} copia(s) de seguridad encontrada(s)"),
        }
    }

    pub fn no_backups(self) -> &'static str {
        match self.language {
            Language::Zh => "该目录中没有可还原的备份",
            Language::ZhTw => "此目錄中沒有可還原的備份",
            Language::En => "No restorable backups were found in this directory",
            Language::Ru => "В этом каталоге нет резервных копий для восстановления",
            Language::Ja => "このディレクトリに復元可能なバックアップはありません",
            Language::De => {
                "In diesem Verzeichnis wurden keine wiederherstellbaren Sicherungen gefunden"
            }
            Language::Es => "No se encontraron copias restaurables en este directorio",
        }
    }

    pub fn help_language(self) -> &'static str {
        match self.language {
            Language::Zh => "↑/↓: 选择语言  Enter: 确认  Esc: 返回功能页",
            Language::ZhTw => "↑/↓: 選擇語言  Enter: 確認  Esc: 返回功能頁",
            Language::En => "↑/↓: Select language  Enter: Confirm  Esc: Return to actions",
            Language::Ru => "↑/↓: Выбор языка  Enter: Подтвердить  Esc: Вернуться к действиям",
            Language::Ja => "↑/↓: 言語選択  Enter: 決定  Esc: 操作画面へ戻る",
            Language::De => "↑/↓: Sprache  Enter: Bestätigen  Esc: Zu Aktionen zurückkehren",
            Language::Es => "↑/↓: Idioma  Enter: Confirmar  Esc: Volver a acciones",
        }
    }

    pub fn help_action(self) -> &'static str {
        match self.language {
            Language::Zh => "↑/↓: 选择操作  Enter: 确认  L: 语言  Esc: 退出",
            Language::ZhTw => "↑/↓: 選擇操作  Enter: 確認  L: 語言  Esc: 結束",
            Language::En => "↑/↓: Select action  Enter: Confirm  L: Language  Esc: Exit",
            Language::Ru => "↑/↓: Выбор действия  Enter: Подтвердить  L: Язык  Esc: Выход",
            Language::Ja => "↑/↓: 操作選択  Enter: 決定  L: 言語  Esc: 終了",
            Language::De => "↑/↓: Aktion  Enter: Bestätigen  L: Sprache  Esc: Beenden",
            Language::Es => "↑/↓: Acción  Enter: Confirmar  L: Idioma  Esc: Salir",
        }
    }

    pub fn help_about(self) -> &'static str {
        match self.language {
            Language::Zh => "Esc: 返回功能页",
            Language::ZhTw => "Esc: 返回功能頁",
            Language::En => "Esc: Return to actions",
            Language::Ru => "Esc: Вернуться к действиям",
            Language::Ja => "Esc: 操作画面へ戻る",
            Language::De => "Esc: Zu Aktionen zurückkehren",
            Language::Es => "Esc: Volver a acciones",
        }
    }

    pub fn help_list(self) -> &'static str {
        match self.language {
            Language::Zh => "←/→: 选择游戏  ↑/↓: 选择实例  Enter: 确认  L: 语言  Esc: 返回",
            Language::ZhTw => "←/→: 選擇遊戲  ↑/↓: 選擇執行個體  Enter: 確認  L: 語言  Esc: 返回",
            Language::En => {
                "←/→: Select game  ↑/↓: Select instance  Enter: Confirm  L: Language  Esc: Back"
            }
            Language::Ru => {
                "←/→: Выбор игры  ↑/↓: Выбор экземпляра  Enter: Подтвердить  L: Язык  Esc: Назад"
            }
            Language::Ja => {
                "←/→: ゲームを選択  ↑/↓: インスタンスを選択  Enter: 決定  L: 言語  Esc: 戻る"
            }
            Language::De => {
                "←/→: Spiel wählen  ↑/↓: Instanz wählen  Enter: Bestätigen  L: Sprache  Esc: Zurück"
            }
            Language::Es => {
                "←/→: Elegir juego  ↑/↓: Elegir instancia  Enter: Confirmar  L: Idioma  Esc: Volver"
            }
        }
    }

    pub fn help_edit(self) -> &'static str {
        match self.language {
            Language::Zh => "Enter: 确认  Esc: 返回  Backspace: 删除",
            Language::ZhTw => "Enter: 確認  Esc: 返回  Backspace: 刪除",
            Language::En => "Enter: Confirm  Esc: Back  Backspace: Delete",
            Language::Ru => "Enter: Подтвердить  Esc: Назад  Backspace: Удалить",
            Language::Ja => "Enter: 決定  Esc: 戻る  Backspace: 削除",
            Language::De => "Enter: Bestätigen  Esc: Zurück  Backspace: Löschen",
            Language::Es => "Enter: Confirmar  Esc: Volver  Backspace: Borrar",
        }
    }

    pub fn cancelled(self) -> &'static str {
        match self.language {
            Language::Zh => "用户取消操作",
            Language::ZhTw => "使用者取消操作",
            Language::En => "Operation cancelled",
            Language::Ru => "Операция отменена",
            Language::Ja => "操作はキャンセルされました",
            Language::De => "Vorgang abgebrochen",
            Language::Es => "Operación cancelada",
        }
    }

    pub fn game_dir_missing(self, path: &str) -> String {
        match self.language {
            Language::Zh => format!("游戏目录不存在或不是目录: {path}"),
            Language::ZhTw => format!("遊戲目錄不存在或不是目錄: {path}"),
            Language::En => {
                format!("The game directory does not exist or is not a directory: {path}")
            }
            Language::Ru => format!("Каталог игры не существует или не является каталогом: {path}"),
            Language::Ja => {
                format!("ゲームディレクトリが存在しないか、ディレクトリではありません: {path}")
            }
            Language::De => {
                format!("Das Spielverzeichnis existiert nicht oder ist kein Verzeichnis: {path}")
            }
            Language::Es => {
                format!("El directorio del juego no existe o no es un directorio: {path}")
            }
        }
    }

    pub fn invalid_mk_dir(self, path: &str) -> String {
        match self.language {
            Language::Zh => format!(
                "{path} 不是有效的 Steam Mir Korabley 目录（需要 Korabli.exe、bin 和 steam_api64.dll）"
            ),
            Language::ZhTw => format!(
                "{path} 不是有效的 Steam Mir Korabley 目錄（需要 Korabli.exe、bin 和 steam_api64.dll）"
            ),
            Language::En => format!(
                "{path} is not a valid Steam Mir Korabley directory (Korabli.exe, bin, and steam_api64.dll are required)"
            ),
            Language::Ru => format!(
                "{path} не является каталогом Steam-версии Mir Korabley (требуются Korabli.exe, bin и steam_api64.dll)"
            ),
            Language::Ja => format!(
                "{path} は有効な Steam Mir Korabley ディレクトリではありません（Korabli.exe、bin、steam_api64.dll が必要です）"
            ),
            Language::De => format!(
                "{path} ist kein gültiges Steam-Mir-Korabley-Verzeichnis (Korabli.exe, bin und steam_api64.dll sind erforderlich)"
            ),
            Language::Es => format!(
                "{path} no es un directorio válido de Mir Korabley para Steam (se requieren Korabli.exe, bin y steam_api64.dll)"
            ),
        }
    }

    pub fn invalid_wows_dir(self, path: &str) -> String {
        match self.language {
            Language::Zh => format!(
                "{path} 不是有效的 Steam World of Warships 目录（需要 WorldOfWarships.exe、bin 和 steam_api64.dll）"
            ),
            Language::ZhTw => format!(
                "{path} 不是有效的 Steam World of Warships 目錄（需要 WorldOfWarships.exe、bin 和 steam_api64.dll）"
            ),
            Language::En => format!(
                "{path} is not a valid Steam World of Warships directory (WorldOfWarships.exe, bin, and steam_api64.dll are required)"
            ),
            Language::Ru => format!(
                "{path} не является каталогом Steam-версии World of Warships (требуются WorldOfWarships.exe, bin и steam_api64.dll)"
            ),
            Language::Ja => format!(
                "{path} は有効な Steam World of Warships ディレクトリではありません（WorldOfWarships.exe、bin、steam_api64.dll が必要です）"
            ),
            Language::De => format!(
                "{path} ist kein gültiges Steam-World-of-Warships-Verzeichnis (WorldOfWarships.exe, bin und steam_api64.dll sind erforderlich)"
            ),
            Language::Es => format!(
                "{path} no es un directorio válido de World of Warships para Steam (se requieren WorldOfWarships.exe, bin y steam_api64.dll)"
            ),
        }
    }

    pub fn loading_latest(self, game_id: &str) -> String {
        match self.language {
            Language::Zh => format!("正在读取 {game_id} 最新版本..."),
            Language::ZhTw => format!("正在讀取 {game_id} 最新版本..."),
            Language::En => format!("Reading the latest {game_id} version..."),
            Language::Ru => format!("Получение последней версии {game_id}..."),
            Language::Ja => format!("{game_id} の最新バージョンを取得中..."),
            Language::De => format!("Neueste Version von {game_id} wird gelesen..."),
            Language::Es => format!("Leyendo la versión más reciente de {game_id}..."),
        }
    }

    pub fn latest(self, center: &str, version: &str) -> String {
        match self.language {
            Language::Zh => format!("{center} 最新版本: {version}"),
            Language::ZhTw => format!("{center} 最新版本: {version}"),
            Language::En => format!("Latest {center} version: {version}"),
            Language::Ru => format!("Последняя версия {center}: {version}"),
            Language::Ja => format!("{center} の最新バージョン: {version}"),
            Language::De => format!("Neueste {center}-Version: {version}"),
            Language::Es => format!("Versión más reciente de {center}: {version}"),
        }
    }

    pub fn reading_archive(self) -> &'static str {
        match self.language {
            Language::Zh => "正在读取 locale 归档索引...",
            Language::ZhTw => "正在讀取 locale 封存檔索引...",
            Language::En => "Reading the locale archive index...",
            Language::Ru => "Чтение индекса архива locale...",
            Language::Ja => "locale アーカイブのインデックスを読み込み中...",
            Language::De => "Index des locale-Archivs wird gelesen...",
            Language::Es => "Leyendo el índice del archivo locale...",
        }
    }

    pub fn archive_builds(self, builds: &str) -> String {
        match self.language {
            Language::Zh => format!("归档 build: {builds}"),
            Language::ZhTw => format!("封存檔 build: {builds}"),
            Language::En => format!("Archive builds: {builds}"),
            Language::Ru => format!("Сборки в архиве: {builds}"),
            Language::Ja => format!("アーカイブの build: {builds}"),
            Language::De => format!("Builds im Archiv: {builds}"),
            Language::Es => format!("Builds del archivo: {builds}"),
        }
    }

    pub fn matched_builds(self, builds: &str) -> String {
        match self.language {
            Language::Zh => format!("将覆盖匹配 build: {builds}"),
            Language::ZhTw => format!("將覆寫相符 build: {builds}"),
            Language::En => format!("Matching builds to replace: {builds}"),
            Language::Ru => format!("Совпавшие сборки для замены: {builds}"),
            Language::Ja => format!("置換する一致 build: {builds}"),
            Language::De => format!("Zu ersetzende passende Builds: {builds}"),
            Language::Es => format!("Builds coincidentes que se reemplazarán: {builds}"),
        }
    }

    pub fn no_build_warning(self) -> &'static str {
        match self.language {
            Language::Zh => "警告：Steam 客户端未匹配到 LGC 最新版本中的任何 build。\n转换可能不会成功。建议先通过 Steam 更新客户端，再重新运行本工具。\n如果继续，只会替换不位于 bin/<build> 下的核心文件。",
            Language::ZhTw => "警告：Steam 客戶端未比對到 GameCenter 最新版本中的任何 build。\n轉換可能不會成功。建議先透過 Steam 更新客戶端，再重新執行本工具。\n若繼續，只會替換不位於 bin/<build> 下的核心檔案。",
            Language::En => "Warning: no Steam client build matches the latest LGC version.\nConversion may fail. Consider updating the client through Steam first.\nIf you continue, only core files outside bin/<build> will be replaced.",
            Language::Ru => "Предупреждение: ни одна сборка клиента Steam не совпадает с последней версией LGC.\nКонвертация может завершиться неудачно. Рекомендуется сначала обновить клиент через Steam.\nПри продолжении будут заменены только основные файлы вне bin/<build>.",
            Language::Ja => "警告: Steam クライアントの build が GameCenter の最新バージョンと一致しません。\n変換に失敗する可能性があります。先に Steam でクライアントを更新してください。\n続行すると、bin/<build> 外のコアファイルのみ置換されます。",
            Language::De => "Warnung: Kein Build des Steam-Clients entspricht der neuesten GameCenter-Version.\nDie Konvertierung kann fehlschlagen. Aktualisiere den Client zuerst über Steam.\nBeim Fortfahren werden nur Kerndateien außerhalb von bin/<build> ersetzt.",
            Language::Es => "Advertencia: ningún build del cliente de Steam coincide con la versión más reciente de GameCenter.\nLa conversión puede fallar. Actualiza primero el cliente mediante Steam.\nSi continúas, solo se reemplazarán los archivos principales fuera de bin/<build>.",
        }
    }

    pub fn continue_prompt(self) -> &'static str {
        match self.language {
            Language::Zh => "仍要继续吗？ [y/N] ",
            Language::ZhTw => "仍要繼續嗎？ [y/N] ",
            Language::En => "Continue anyway? [y/N] ",
            Language::Ru => "Всё равно продолжить? [y/N] ",
            Language::Ja => "このまま続行しますか？ [y/N] ",
            Language::De => "Trotzdem fortfahren? [y/N] ",
            Language::Es => "¿Continuar de todos modos? [y/N] ",
        }
    }

    pub fn downloading(self, name: &str) -> String {
        match self.language {
            Language::Zh => format!("下载 {name}"),
            Language::ZhTw => format!("下載 {name}"),
            Language::En => format!("Downloading {name}"),
            Language::Ru => format!("Загрузка {name}"),
            Language::Ja => format!("{name} をダウンロード中"),
            Language::De => format!("{name} wird heruntergeladen"),
            Language::Es => format!("Descargando {name}"),
        }
    }

    pub fn backup_path(self, path: &str) -> String {
        match self.language {
            Language::Zh => format!("备份目录: {path}"),
            Language::ZhTw => format!("備份目錄: {path}"),
            Language::En => format!("Backup directory: {path}"),
            Language::Ru => format!("Каталог резервной копии: {path}"),
            Language::Ja => format!("バックアップディレクトリ: {path}"),
            Language::De => format!("Sicherungsverzeichnis: {path}"),
            Language::Es => format!("Directorio de copia de seguridad: {path}"),
        }
    }

    pub fn conversion_done(self, written: usize, backed_up: usize) -> String {
        match self.language {
            Language::Zh => format!("转换完成：写入 {written} 个文件，备份了 {backed_up} 个原文件。"),
            Language::ZhTw => format!("轉換完成：寫入 {written} 個檔案，備份了 {backed_up} 個原始檔案。"),
            Language::En => format!(
                "Conversion complete: wrote {written} file(s), backed up {backed_up} original file(s)."
            ),
            Language::Ru => format!(
                "Конвертация завершена: записано файлов: {written}, сохранено оригиналов: {backed_up}."
            ),
            Language::Ja => format!(
                "変換完了: {written} 個のファイルを書き込み、{backed_up} 個の元ファイルをバックアップしました。"
            ),
            Language::De => format!(
                "Konvertierung abgeschlossen: {written} Datei(en) geschrieben, {backed_up} Originaldatei(en) gesichert."
            ),
            Language::Es => format!(
                "Conversión completada: {written} archivo(s) escrito(s), {backed_up} original(es) respaldado(s)."
            ),
        }
    }

    pub fn import_installed_game(self, game: GameKind) -> &'static str {
        match (self.language, game) {
            (Language::Zh, GameKind::Mk) => {
                "请在 Lesta Game Center 的“所有游戏”标签页中选择“导入已安装游戏”导入该目录。"
            }
            (Language::ZhTw, GameKind::Mk) => {
                "請在 Lesta Game Center 的「所有遊戲」分頁中選擇「匯入已安裝的遊戲」以匯入此目錄。"
            }
            (Language::En, GameKind::Mk) => {
                "In Lesta Game Center, open All Games and select Import Installed Games to import this directory."
            }
            (Language::Ru, GameKind::Mk) => {
                "В Lesta Game Center откройте вкладку «Все игры» и выберите «Импортировать установленные игры», чтобы импортировать этот каталог."
            }
            (Language::Ja, GameKind::Mk) => {
                "Lesta Game Center の「すべてのゲーム」タブで「インストール済みゲームをインポート」を選択し、このディレクトリをインポートしてください。"
            }
            (Language::De, GameKind::Mk) => {
                "Öffne in Lesta Game Center den Tab „Alle Spiele“ und wähle „Installierte Spiele importieren“, um dieses Verzeichnis zu importieren."
            }
            (Language::Es, GameKind::Mk) => {
                "En Lesta Game Center, abre la pestaña «Todos los juegos» y selecciona «Importar juegos instalados» para importar este directorio."
            }
            (Language::Zh, GameKind::Wows) => {
                "请在 Wargaming.net Game Center 的“所有游戏”标签页中选择“导入已安装游戏”导入该目录。"
            }
            (Language::ZhTw, GameKind::Wows) => {
                "請在 Wargaming.net Game Center 的「所有遊戲」分頁中選擇「匯入已安裝的遊戲」以匯入此目錄。"
            }
            (Language::En, GameKind::Wows) => {
                "In Wargaming.net Game Center, open All Games and select Import Installed Games to import this directory."
            }
            (Language::Ru, GameKind::Wows) => {
                "В Wargaming.net Game Center откройте вкладку «Все игры» и выберите «Импортировать установленные игры», чтобы импортировать этот каталог."
            }
            (Language::Ja, GameKind::Wows) => {
                "Wargaming.net Game Center の「すべてのゲーム」タブで「インストール済みゲームをインポート」を選択し、このディレクトリをインポートしてください。"
            }
            (Language::De, GameKind::Wows) => {
                "Öffne in Wargaming.net Game Center den Tab „Alle Spiele“ und wähle „Installierte Spiele importieren“, um dieses Verzeichnis zu importieren."
            }
            (Language::Es, GameKind::Wows) => {
                "En Wargaming.net Game Center, abre la pestaña «Todos los juegos» y selecciona «Importar juegos instalados» para importar este directorio."
            }
        }
    }

    pub fn restore_done(self, restored: usize, removed: usize) -> String {
        match self.language {
            Language::Zh => format!("还原完成：恢复 {restored} 个原文件，删除 {removed} 个转换新增文件。"),
            Language::ZhTw => format!("還原完成：復原 {restored} 個原始檔案，刪除 {removed} 個轉換時新增的檔案。"),
            Language::En => format!(
                "Restore complete: restored {restored} original file(s), removed {removed} conversion-created file(s)."
            ),
            Language::Ru => format!(
                "Восстановление завершено: восстановлено файлов: {restored}, удалено добавленных файлов: {removed}."
            ),
            Language::Ja => format!(
                "復元完了: {restored} 個の元ファイルを復元し、変換時に追加された {removed} 個のファイルを削除しました。"
            ),
            Language::De => format!(
                "Wiederherstellung abgeschlossen: {restored} Originaldatei(en) wiederhergestellt, {removed} bei der Konvertierung erstellte Datei(en) gelöscht."
            ),
            Language::Es => format!(
                "Restauración completada: {restored} archivo(s) original(es) restaurado(s), {removed} archivo(s) creado(s) por la conversión eliminado(s)."
            ),
        }
    }

    pub fn legacy_restore_warning(self) -> &'static str {
        match self.language {
            Language::Zh => "警告：这是旧格式备份，只恢复了其中保存的原文件；无法识别并删除转换时新增的文件。",
            Language::ZhTw => "警告：這是舊格式備份，只還原了其中儲存的原始檔案；無法識別並刪除轉換時新增的檔案。",
            Language::En => "Warning: this is a legacy backup. Saved originals were restored, but conversion-created files could not be identified or removed.",
            Language::Ru => "Предупреждение: это резервная копия старого формата. Оригиналы восстановлены, но добавленные при конвертации файлы невозможно определить и удалить.",
            Language::Ja => "警告: これは旧形式のバックアップです。保存された元ファイルは復元されましたが、変換時に追加されたファイルは特定・削除できません。",
            Language::De => "Warnung: Dies ist eine Sicherung im alten Format. Gesicherte Originale wurden wiederhergestellt, bei der Konvertierung erstellte Dateien konnten jedoch nicht erkannt oder gelöscht werden.",
            Language::Es => "Advertencia: esta copia usa el formato antiguo. Se restauraron los originales guardados, pero no se pudieron identificar ni eliminar los archivos creados por la conversión.",
        }
    }

    pub fn log_title(self) -> &'static str {
        match self.language {
            Language::Zh => "执行日志",
            Language::ZhTw => "執行記錄",
            Language::En => "Operation log",
            Language::Ru => "Журнал операции",
            Language::Ja => "操作ログ",
            Language::De => "Vorgangsprotokoll",
            Language::Es => "Registro de operación",
        }
    }

    pub fn running(self) -> &'static str {
        match self.language {
            Language::Zh => "正在执行…",
            Language::ZhTw => "正在執行…",
            Language::En => "Running…",
            Language::Ru => "Выполняется…",
            Language::Ja => "実行中…",
            Language::De => "Wird ausgeführt…",
            Language::Es => "En curso…",
        }
    }

    pub fn succeeded(self) -> &'static str {
        match self.language {
            Language::Zh => "操作成功完成",
            Language::ZhTw => "操作成功完成",
            Language::En => "Operation completed successfully",
            Language::Ru => "Операция успешно завершена",
            Language::Ja => "操作が正常に完了しました",
            Language::De => "Vorgang erfolgreich abgeschlossen",
            Language::Es => "Operación completada correctamente",
        }
    }

    pub fn failed(self) -> &'static str {
        match self.language {
            Language::Zh => "操作失败",
            Language::ZhTw => "操作失敗",
            Language::En => "Operation failed",
            Language::Ru => "Операция завершилась ошибкой",
            Language::Ja => "操作に失敗しました",
            Language::De => "Vorgang fehlgeschlagen",
            Language::Es => "La operación ha fallado",
        }
    }

    pub fn help_running(self) -> &'static str {
        match self.language {
            Language::Zh => "↑/↓: 滚动日志  状态: 请等待操作完成",
            Language::ZhTw => "↑/↓: 捲動記錄  狀態: 請等待操作完成",
            Language::En => "↑/↓: Scroll log  Status: Wait for completion",
            Language::Ru => "↑/↓: Прокрутка  Статус: Дождитесь завершения",
            Language::Ja => "↑/↓: ログをスクロール  状態: 完了までお待ちください",
            Language::De => "↑/↓: Protokoll scrollen  Status: Auf Abschluss warten",
            Language::Es => "↑/↓: Desplazar registro  Estado: Espera a que termine",
        }
    }

    pub fn help_confirm(self) -> &'static str {
        match self.language {
            Language::Zh => "Y: 继续  N: 取消",
            Language::ZhTw => "Y: 繼續  N: 取消",
            Language::En => "Y: Continue  N: Cancel",
            Language::Ru => "Y/Д: Продолжить  N/Н: Отмена",
            Language::Ja => "Y: 続行  N: キャンセル",
            Language::De => "Y: Fortfahren  N: Abbrechen",
            Language::Es => "Y: Continuar  N: Cancelar",
        }
    }

    pub fn exit_confirm(self) -> &'static str {
        match self.language {
            Language::Zh => "确定要退出应用吗？",
            Language::ZhTw => "確定要結束應用程式嗎？",
            Language::En => "Exit the application?",
            Language::Ru => "Выйти из приложения?",
            Language::Ja => "アプリケーションを終了しますか？",
            Language::De => "Anwendung beenden?",
            Language::Es => "¿Salir de la aplicación?",
        }
    }

    pub fn help_exit_confirm(self) -> &'static str {
        match self.language {
            Language::Zh => "Enter: 确认退出  Esc: 返回功能页",
            Language::ZhTw => "Enter: 確認結束  Esc: 返回功能頁",
            Language::En => "Enter: Exit  Esc: Return to actions",
            Language::Ru => "Enter: Выйти  Esc: Вернуться к действиям",
            Language::Ja => "Enter: 終了  Esc: 操作画面へ戻る",
            Language::De => "Enter: Beenden  Esc: Zu Aktionen zurückkehren",
            Language::Es => "Enter: Salir  Esc: Volver a acciones",
        }
    }

    pub fn help_log_return(self) -> &'static str {
        match self.language {
            Language::Zh => "↑/↓: 滚动日志  Enter/Esc: 返回功能页",
            Language::ZhTw => "↑/↓: 捲動記錄  Enter/Esc: 返回功能頁",
            Language::En => "↑/↓: Scroll log  Enter/Esc: Return to actions",
            Language::Ru => "↑/↓: Прокрутка  Enter/Esc: Вернуться к действиям",
            Language::Ja => "↑/↓: ログをスクロール  Enter/Esc: 操作画面へ戻る",
            Language::De => "↑/↓: Protokoll scrollen  Enter/Esc: Zu Aktionen",
            Language::Es => "↑/↓: Desplazar registro  Enter/Esc: Volver a acciones",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_all_languages_with_native_names() {
        assert_eq!(Language::ALL.len(), 7);
        assert_eq!(
            Language::ALL.map(Language::native_name),
            [
                "简体中文",
                "繁體中文",
                "English",
                "Русский",
                "日本語",
                "Deutsch",
                "Español",
            ]
        );
    }

    #[test]
    fn uses_localized_brand_prefixes_in_titles() {
        for language in [Language::Zh, Language::ZhTw, Language::Ja] {
            assert!(language.title().starts_with("澪刻 "));
        }
        for language in [Language::En, Language::Ru, Language::De, Language::Es] {
            assert!(language.title().starts_with("LocalizedKorabli "));
        }
    }
}
