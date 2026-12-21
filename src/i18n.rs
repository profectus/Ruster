#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Locale {
    En,
    Cs,
    De,
    Es,
    Fr,
    It,
    Pl,
    Pt,
    Zh,
    Ja,
}

impl Locale {
    pub const ALL: &'static [Locale] = &[
        Locale::En,
        Locale::Cs,
        Locale::De,
        Locale::Es,
        Locale::Fr,
        Locale::It,
        Locale::Pl,
        Locale::Pt,
        Locale::Zh,
        Locale::Ja,
    ];

    pub fn as_code(&self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Cs => "cs",
            Locale::De => "de",
            Locale::Es => "es",
            Locale::Fr => "fr",
            Locale::It => "it",
            Locale::Pl => "pl",
            Locale::Pt => "pt",
            Locale::Zh => "zh",
            Locale::Ja => "ja",
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "cs" | "cz" | "czech" => Locale::Cs,
            "de" | "german" => Locale::De,
            "es" | "spanish" => Locale::Es,
            "fr" | "french" => Locale::Fr,
            "it" | "italian" => Locale::It,
            "pl" | "polish" => Locale::Pl,
            "pt" | "portuguese" => Locale::Pt,
            "zh" | "cn" | "chinese" => Locale::Zh,
            "ja" | "jp" | "japanese" => Locale::Ja,
            _ => Locale::En,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Locale::En => "English",
            Locale::Cs => "Čeština",
            Locale::De => "Deutsch",
            Locale::Es => "Español",
            Locale::Fr => "Français",
            Locale::It => "Italiano",
            Locale::Pl => "Polski",
            Locale::Pt => "Português",
            Locale::Zh => "简体中文",
            Locale::Ja => "日本語",
        }
    }

    pub fn english_name(&self) -> &'static str {
        match self {
            Locale::En => "English",
            Locale::Cs => "Czech",
            Locale::De => "German",
            Locale::Es => "Spanish",
            Locale::Fr => "French",
            Locale::It => "Italian",
            Locale::Pl => "Polish",
            Locale::Pt => "Portuguese",
            Locale::Zh => "Chinese (Simplified)",
            Locale::Ja => "Japanese",
        }
    }

    pub fn flag(&self) -> &'static str {
        match self {
            Locale::En => "🇺🇸",
            Locale::Cs => "🇨🇿",
            Locale::De => "🇩🇪",
            Locale::Es => "🇪🇸",
            Locale::Fr => "🇫🇷",
            Locale::It => "🇮🇹",
            Locale::Pl => "🇵🇱",
            Locale::Pt => "🇵🇹",
            Locale::Zh => "🇨🇳",
            Locale::Ja => "🇯🇵",
        }
    }

    #[allow(dead_code)]
    pub fn next(&self) -> Self {
        match self {
            Locale::En => Locale::Cs,
            Locale::Cs => Locale::De,
            Locale::De => Locale::Es,
            Locale::Es => Locale::Fr,
            Locale::Fr => Locale::It,
            Locale::It => Locale::Pl,
            Locale::Pl => Locale::Pt,
            Locale::Pt => Locale::Zh,
            Locale::Zh => Locale::Ja,
            Locale::Ja => Locale::En,
        }
    }
}

#[derive(Clone, Copy)]
pub struct I18n {
    pub locale: Locale,
}

#[allow(dead_code)]
impl I18n {
    pub const fn new(locale: Locale) -> Self {
        Self { locale }
    }

    // --- App & Menu Bar ---
    pub fn menu_connections(&self) -> &'static str {
        match self.locale {
            Locale::En => "Connections",
            Locale::Cs => "Spojení",
            Locale::De => "Verbindungen",
            Locale::Es => "Conexiones",
            Locale::Fr => "Connexions",
            Locale::It => "Connessioni",
            Locale::Pl => "Połączenia",
            Locale::Pt => "Conexões",
            Locale::Zh => "连接",
            Locale::Ja => "接続",
        }
    }

    pub fn menu_view(&self) -> &'static str {
        match self.locale {
            Locale::En => "View",
            Locale::Cs => "Zobrazení",
            Locale::De => "Ansicht",
            Locale::Es => "Ver",
            Locale::Fr => "Présentation",
            Locale::It => "Vista",
            Locale::Pl => "Widok",
            Locale::Pt => "Visualizar",
            Locale::Zh => "视图",
            Locale::Ja => "表示",
        }
    }

    pub fn menu_actions(&self) -> &'static str {
        match self.locale {
            Locale::En => "Actions",
            Locale::Cs => "Akce",
            Locale::De => "Aktionen",
            Locale::Es => "Acciones",
            Locale::Fr => "Actions",
            Locale::It => "Azioni",
            Locale::Pl => "Akcje",
            Locale::Pt => "Ações",
            Locale::Zh => "操作",
            Locale::Ja => "アクション",
        }
    }

    pub fn menu_site_manager(&self) -> &'static str {
        match self.locale {
            Locale::En => "Connection Manager...",
            Locale::Cs => "Správce spojení...",
            Locale::De => "Verbindungsmanager...",
            Locale::Es => "Gestor de conexiones...",
            Locale::Fr => "Gestionnaire de connexions...",
            Locale::It => "Gestione connessioni...",
            Locale::Pl => "Menedżer połączeń...",
            Locale::Pt => "Gerenciador de conexões...",
            Locale::Zh => "站点管理器...",
            Locale::Ja => "接続マネージャー...",
        }
    }

    pub fn menu_import_config(&self) -> &'static str {
        match self.locale {
            Locale::En => "Import Settings & Servers...",
            Locale::Cs => "Importovat nastavení a servery...",
            Locale::De => "Einstellungen & Server importieren...",
            Locale::Es => "Importar configuración y servidores...",
            Locale::Fr => "Importer la configuration et les serveurs...",
            Locale::It => "Importa impostazioni e server...",
            Locale::Pl => "Importuj ustawienia i serwery...",
            Locale::Pt => "Importar configurações e servidores...",
            Locale::Zh => "导入设置与服务器...",
            Locale::Ja => "設定とサーバーをインポート...",
        }
    }

    pub fn menu_export_config(&self) -> &'static str {
        match self.locale {
            Locale::En => "Export Backup...",
            Locale::Cs => "Exportovat zálohu...",
            Locale::De => "Backup exportieren...",
            Locale::Es => "Exportar copia de seguridad...",
            Locale::Fr => "Exporter la sauvegarde...",
            Locale::It => "Esporta backup...",
            Locale::Pl => "Eksportuj kopię zapasową...",
            Locale::Pt => "Exportar backup...",
            Locale::Zh => "导出备份...",
            Locale::Ja => "バックアップをエクスポート...",
        }
    }

    pub fn menu_quick_filter(&self) -> &'static str {
        match self.locale {
            Locale::En => "Quick Filter...",
            Locale::Cs => "Rychlý filtr...",
            Locale::De => "Schnellfilter...",
            Locale::Es => "Filtro rápido...",
            Locale::Fr => "Filtre rapide...",
            Locale::It => "Filtro rapido...",
            Locale::Pl => "Szybki filtr...",
            Locale::Pt => "Filtro rápido...",
            Locale::Zh => "快速过滤...",
            Locale::Ja => "クイックフィルター...",
        }
    }

    pub fn menu_toggle_dual_pane(&self) -> &'static str {
        match self.locale {
            Locale::En => "Toggle Local Pane",
            Locale::Cs => "Přepnout lokální panel",
            Locale::De => "Lokales Fenster umschalten",
            Locale::Es => "Alternar panel local",
            Locale::Fr => "Basculer panneau local",
            Locale::It => "Attiva/disattiva pannello locale",
            Locale::Pl => "Przełącz panel lokalny",
            Locale::Pt => "Alternar painel local",
            Locale::Zh => "切换本地面板",
            Locale::Ja => "ローカルパネル切り替え",
        }
    }

    pub fn menu_swap_panes(&self) -> &'static str {
        match self.locale {
            Locale::En => "Swap Left and Right Panes",
            Locale::Cs => "Prohodit levou a pravou stranu",
            Locale::De => "Seiten vertauschen",
            Locale::Es => "Intercambiar paneles",
            Locale::Fr => "Inverser les panneaux",
            Locale::It => "Scambia pannelli",
            Locale::Pl => "Zamień panele miejscami",
            Locale::Pt => "Alternar lados dos painéis",
            Locale::Zh => "左右面板对调",
            Locale::Ja => "左右パネルを入れ替え",
        }
    }

    pub fn menu_toggle_local_tree(&self) -> &'static str {
        match self.locale {
            Locale::En => "Toggle Local Directory Tree",
            Locale::Cs => "Přepnout lokální strom složek",
            Locale::De => "Lokalen Ordnerbaum umschalten",
            Locale::Es => "Alternar árbol local",
            Locale::Fr => "Arborescence locale",
            Locale::It => "Albero directory locale",
            Locale::Pl => "Przełącz lokalne drzewo",
            Locale::Pt => "Alternar árvore local",
            Locale::Zh => "切换本地目录树",
            Locale::Ja => "ローカルツリー切り替え",
        }
    }

    pub fn menu_toggle_remote_tree(&self) -> &'static str {
        match self.locale {
            Locale::En => "Toggle Remote Directory Tree",
            Locale::Cs => "Přepnout vzdálený strom složek",
            Locale::De => "Entfernten Ordnerbaum umschalten",
            Locale::Es => "Alternar árbol remoto",
            Locale::Fr => "Arborescence distante",
            Locale::It => "Albero directory remota",
            Locale::Pl => "Przełącz zdalne drzewo",
            Locale::Pt => "Alternar árvore remota",
            Locale::Zh => "切换远程目录树",
            Locale::Ja => "リモートツリー切り替え",
        }
    }

    pub fn menu_toggle_hidden(&self) -> &'static str {
        match self.locale {
            Locale::En => "Show Hidden Files",
            Locale::Cs => "Zobrazit skryté soubory",
            Locale::De => "Versteckte Dateien anzeigen",
            Locale::Es => "Mostrar archivos ocultos",
            Locale::Fr => "Afficher fichiers cachés",
            Locale::It => "Mostra file nascosti",
            Locale::Pl => "Pokaż ukryte pliki",
            Locale::Pt => "Mostrar arquivos ocultos",
            Locale::Zh => "显示隐藏文件",
            Locale::Ja => "隠しファイルを表示",
        }
    }

    pub fn menu_toggle_function_bar(&self) -> &'static str {
        match self.locale {
            Locale::En => "Show Bottom Shortcut Bar",
            Locale::Cs => "Zobrazit spodní lištu zkratek",
            Locale::De => "Untere Funktionsleiste anzeigen",
            Locale::Es => "Mostrar barra inferior de atajos",
            Locale::Fr => "Afficher la barre inférieure de raccourcis",
            Locale::It => "Mostra barra inferiore scorciatoie",
            Locale::Pl => "Pokaż dolny pasek skrótów",
            Locale::Pt => "Mostrar barra inferior de atalhos",
            Locale::Zh => "显示底部快捷键栏",
            Locale::Ja => "下部ショートカットバーを表示",
        }
    }

    pub fn menu_toggle_queue(&self) -> &'static str {
        match self.locale {
            Locale::En => "Show Transfer Queue",
            Locale::Cs => "Zobrazit panel přenosů",
            Locale::De => "Warteschlange anzeigen",
            Locale::Es => "Mostrar cola de transferencias",
            Locale::Fr => "Afficher file d'attente",
            Locale::It => "Mostra coda trasferimenti",
            Locale::Pl => "Pokaż kolejkę transferu",
            Locale::Pt => "Mostrar fila de transferências",
            Locale::Zh => "显示传输队列",
            Locale::Ja => "転送キューを表示",
        }
    }

    pub fn menu_refresh(&self) -> &'static str {
        match self.locale {
            Locale::En => "Refresh Panes",
            Locale::Cs => "Obnovit panely",
            Locale::De => "Aktualisieren",
            Locale::Es => "Actualizar",
            Locale::Fr => "Actualiser",
            Locale::It => "Aggiorna",
            Locale::Pl => "Odśwież",
            Locale::Pt => "Atualizar",
            Locale::Zh => "刷新面板",
            Locale::Ja => "最新の情報に更新",
        }
    }

    pub fn menu_switch_language(&self) -> &'static str {
        match self.locale {
            Locale::En => "Language Settings...",
            Locale::Cs => "Nastavení jazyka...",
            Locale::De => "Spracheinstellungen...",
            Locale::Es => "Configuración de idioma...",
            Locale::Fr => "Paramètres de langue...",
            Locale::It => "Impostazioni lingua...",
            Locale::Pl => "Ustawienia języka...",
            Locale::Pt => "Configurações de idioma...",
            Locale::Zh => "语言设置...",
            Locale::Ja => "言語設定...",
        }
    }

    pub fn menu_toggle_theme(&self) -> &'static str {
        match self.locale {
            Locale::En => "Toggle Dark / Light Theme",
            Locale::Cs => "Přepnout tmavý / světlý motiv",
            Locale::De => "Dunkles / Helles Design umschalten",
            Locale::Es => "Cambiar tema oscuro / claro",
            Locale::Fr => "Basculer thème sombre / clair",
            Locale::It => "Cambia tema scuro / chiaro",
            Locale::Pl => "Przełącz ciemny / jasny motyw",
            Locale::Pt => "Alternar tema escuro / claro",
            Locale::Zh => "切换深色 / 浅色主题",
            Locale::Ja => "ダーク / ライトテーマ切り替え",
        }
    }

    // --- Appearance & Theme ---
    pub fn theme_section_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "APPEARANCE & THEME",
            Locale::Cs => "VZHLED A MOTIV",
            Locale::De => "ERSCHEINUNGSBILD & DESIGN",
            Locale::Es => "ASPECTO Y TEMA",
            Locale::Fr => "APPARENCE & THÈME",
            Locale::It => "ASPETTO E TEMA",
            Locale::Pl => "WYGLĄD I MOTYW",
            Locale::Pt => "APARÊNCIA E TEMA",
            Locale::Zh => "外观与主题",
            Locale::Ja => "外観とテーマ",
        }
    }

    pub fn theme_light_label(&self) -> &'static str {
        match self.locale {
            Locale::En => "Light",
            Locale::Cs => "Světlý",
            Locale::De => "Hell",
            Locale::Es => "Claro",
            Locale::Fr => "Clair",
            Locale::It => "Chiaro",
            Locale::Pl => "Jasny",
            Locale::Pt => "Claro",
            Locale::Zh => "浅色",
            Locale::Ja => "ライト",
        }
    }

    pub fn theme_dark_label(&self) -> &'static str {
        match self.locale {
            Locale::En => "Dark",
            Locale::Cs => "Tmavý",
            Locale::De => "Dunkel",
            Locale::Es => "Oscuro",
            Locale::Fr => "Sombre",
            Locale::It => "Scuro",
            Locale::Pl => "Ciemny",
            Locale::Pt => "Escuro",
            Locale::Zh => "深色",
            Locale::Ja => "ダーク",
        }
    }

    pub fn theme_desc(&self) -> &'static str {
        match self.locale {
            Locale::En => "Choose between Light and Dark theme",
            Locale::Cs => "Vyberte si mezi světlým a tmavým motivem",
            Locale::De => "Wählen Sie zwischen hellem und dunklem Design",
            Locale::Es => "Elija entre tema claro u oscuro",
            Locale::Fr => "Choisissez entre le thème clair et sombre",
            Locale::It => "Scegli tra tema chiaro o scuro",
            Locale::Pl => "Wybierz między jasnym a ciemnym motywem",
            Locale::Pt => "Escolha entre o tema claro e escuro",
            Locale::Zh => "在浅色和深色主题之间选择",
            Locale::Ja => "ライトとダークのテーマを選択",
        }
    }

    pub fn theme_light_desc(&self) -> &'static str {
        match self.locale {
            Locale::En => "Default clear appearance",
            Locale::Cs => "Výchozí světlý vzhled",
            Locale::De => "Standardmäßiges helles Design",
            Locale::Es => "Aspecto claro predeterminado",
            Locale::Fr => "Apparence claire par défaut",
            Locale::It => "Aspetto chiaro predefinito",
            Locale::Pl => "Domyślny jasny wygląd",
            Locale::Pt => "Aparência clara padrão",
            Locale::Zh => "默认浅色外观",
            Locale::Ja => "標準のライト外観",
        }
    }

    pub fn theme_dark_desc(&self) -> &'static str {
        match self.locale {
            Locale::En => "High-contrast dark appearance",
            Locale::Cs => "Kontrastní tmavý vzhled",
            Locale::De => "Kontrastreiches dunkles Design",
            Locale::Es => "Aspecto oscuro de alto contraste",
            Locale::Fr => "Apparence sombre contrastée",
            Locale::It => "Aspetto scuro ad alto contrasto",
            Locale::Pl => "Kontrastowy ciemny wygląd",
            Locale::Pt => "Aparência escura de alto contraste",
            Locale::Zh => "高对比度深色外观",
            Locale::Ja => "高コントラストのダーク外観",
        }
    }

    // --- Language Section in Settings ---
    pub fn language_section_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "LANGUAGE",
            Locale::Cs => "JAZYK",
            Locale::De => "SPRACHE",
            Locale::Es => "IDIOMA",
            Locale::Fr => "LANGUE",
            Locale::It => "LINGUA",
            Locale::Pl => "JĘZYK",
            Locale::Pt => "IDIOMA",
            Locale::Zh => "语言",
            Locale::Ja => "言語",
        }
    }

    pub fn language_desc(&self) -> &'static str {
        match self.locale {
            Locale::En => "Choose application interface language",
            Locale::Cs => "Vyberte jazyk uživatelského rozhraní aplikace",
            Locale::De => "Wählen Sie die Sprache der Benutzeroberfläche",
            Locale::Es => "Seleccione el idioma de la interfaz",
            Locale::Fr => "Choisissez la langue de l'interface",
            Locale::It => "Scegli la lingua dell'interfaccia",
            Locale::Pl => "Wybierz język interfejsu aplikacji",
            Locale::Pt => "Escolha o idioma da interface",
            Locale::Zh => "选择应用程序界面语言",
            Locale::Ja => "アプリケーションの表示言語を選択",
        }
    }

    // --- Actions ---
    pub fn act_open(&self) -> &'static str {
        match self.locale {
            Locale::En => "Open",
            Locale::Cs => "Otevřít",
            Locale::De => "Öffnen",
            Locale::Es => "Abrir",
            Locale::Fr => "Ouvrir",
            Locale::It => "Apri",
            Locale::Pl => "Otwórz",
            Locale::Pt => "Abrir",
            Locale::Zh => "打开",
            Locale::Ja => "開く",
        }
    }

    pub fn act_edit(&self) -> &'static str {
        match self.locale {
            Locale::En => "Edit",
            Locale::Cs => "Upravit",
            Locale::De => "Bearbeiten",
            Locale::Es => "Editar",
            Locale::Fr => "Modifier",
            Locale::It => "Modifica",
            Locale::Pl => "Edytuj",
            Locale::Pt => "Editar",
            Locale::Zh => "编辑",
            Locale::Ja => "編集",
        }
    }

    pub fn act_edit_in_editor(&self) -> &'static str {
        match self.locale {
            Locale::En => "Edit in Editor",
            Locale::Cs => "Upravit v editoru",
            Locale::De => "Im Editor bearbeiten",
            Locale::Es => "Editar en el editor",
            Locale::Fr => "Modifier dans l'éditeur",
            Locale::It => "Modifica nell'editor",
            Locale::Pl => "Edytuj w edytorze",
            Locale::Pt => "Editar no editor",
            Locale::Zh => "在编辑器中编辑",
            Locale::Ja => "エディタで編集",
        }
    }

    pub fn act_open_in_app(&self) -> &'static str {
        match self.locale {
            Locale::En => "Open in Application...",
            Locale::Cs => "Otevřít v aplikaci...",
            Locale::De => "Mit Anwendung öffnen...",
            Locale::Es => "Abrir con la aplicación...",
            Locale::Fr => "Ouvrir avec l'application...",
            Locale::It => "Apri con l'applicazione...",
            Locale::Pl => "Otwórz w aplikacji...",
            Locale::Pt => "Abrir no aplicativo...",
            Locale::Zh => "用其他应用打开...",
            Locale::Ja => "アプリケーションで開く...",
        }
    }

    pub fn act_copy(&self) -> &'static str {
        match self.locale {
            Locale::En => "Copy",
            Locale::Cs => "Kopírovat",
            Locale::De => "Kopieren",
            Locale::Es => "Copiar",
            Locale::Fr => "Copier",
            Locale::It => "Copia",
            Locale::Pl => "Kopiuj",
            Locale::Pt => "Copiar",
            Locale::Zh => "复制",
            Locale::Ja => "コピー",
        }
    }

    pub fn act_move(&self) -> &'static str {
        match self.locale {
            Locale::En => "Move",
            Locale::Cs => "Přesunout",
            Locale::De => "Verschieben",
            Locale::Es => "Mover",
            Locale::Fr => "Déplacer",
            Locale::It => "Sposta",
            Locale::Pl => "Przenieś",
            Locale::Pt => "Mover",
            Locale::Zh => "移动",
            Locale::Ja => "移動",
        }
    }

    pub fn act_new_folder(&self) -> &'static str {
        match self.locale {
            Locale::En => "New Folder...",
            Locale::Cs => "Nová složka...",
            Locale::De => "Neuer Ordner...",
            Locale::Es => "Nueva carpeta...",
            Locale::Fr => "Nouveau dossier...",
            Locale::It => "Nuova cartella...",
            Locale::Pl => "Nowy folder...",
            Locale::Pt => "Nova pasta...",
            Locale::Zh => "新建文件夹...",
            Locale::Ja => "新規フォルダ...",
        }
    }

    pub fn act_rename(&self) -> &'static str {
        match self.locale {
            Locale::En => "Rename...",
            Locale::Cs => "Přejmenovat...",
            Locale::De => "Umbenennen...",
            Locale::Es => "Renombrar...",
            Locale::Fr => "Renommer...",
            Locale::It => "Rinomina...",
            Locale::Pl => "Zmień nazwę...",
            Locale::Pt => "Renomear...",
            Locale::Zh => "重命名...",
            Locale::Ja => "名前を変更...",
        }
    }

    pub fn act_delete(&self) -> &'static str {
        match self.locale {
            Locale::En => "Delete...",
            Locale::Cs => "Smazat...",
            Locale::De => "Löschen...",
            Locale::Es => "Eliminar...",
            Locale::Fr => "Supprimer...",
            Locale::It => "Elimina...",
            Locale::Pl => "Usuń...",
            Locale::Pt => "Excluir...",
            Locale::Zh => "删除...",
            Locale::Ja => "削除...",
        }
    }

    pub fn act_permissions(&self) -> &'static str {
        match self.locale {
            Locale::En => "Permissions (CHMOD)...",
            Locale::Cs => "Oprávnění (CHMOD)...",
            Locale::De => "Berechtigungen (CHMOD)...",
            Locale::Es => "Permisos (CHMOD)...",
            Locale::Fr => "Permissions (CHMOD)...",
            Locale::It => "Permessi (CHMOD)...",
            Locale::Pl => "Uprawnienia (CHMOD)...",
            Locale::Pt => "Permissões (CHMOD)...",
            Locale::Zh => "权限 (CHMOD)...",
            Locale::Ja => "アクセス権 (CHMOD)...",
        }
    }

    pub fn act_synchronize(&self) -> &'static str {
        match self.locale {
            Locale::En => "Synchronize Directories...",
            Locale::Cs => "Synchronizovat adresáře...",
            Locale::De => "Verzeichnisse synchronisieren...",
            Locale::Es => "Sincronizar directorios...",
            Locale::Fr => "Synchroniser répertoires...",
            Locale::It => "Sincronizza cartelle...",
            Locale::Pl => "Synchronizuj katalogi...",
            Locale::Pt => "Sincronizar diretórios...",
            Locale::Zh => "同步目录...",
            Locale::Ja => "ディレクトリを同期...",
        }
    }

    pub fn act_reveal_in_finder(&self) -> &'static str {
        match self.locale {
            Locale::En => "Reveal in Finder",
            Locale::Cs => "Zobrazit ve Finderu",
            Locale::De => "Im Finder anzeigen",
            Locale::Es => "Mostrar en Finder",
            Locale::Fr => "Afficher dans le Finder",
            Locale::It => "Mostra nel Finder",
            Locale::Pl => "Pokaż w Finderze",
            Locale::Pt => "Revelar no Finder",
            Locale::Zh => "在访达中显示",
            Locale::Ja => "Finderで表示",
        }
    }

    pub fn act_open_in_terminal(&self) -> &'static str {
        match self.locale {
            Locale::En => "Open in Terminal",
            Locale::Cs => "Otevřít v Terminálu",
            Locale::De => "Im Terminal öffnen",
            Locale::Es => "Abrir en Terminal",
            Locale::Fr => "Ouvrir dans le Terminal",
            Locale::It => "Apri nel Terminale",
            Locale::Pl => "Otwórz w Terminalu",
            Locale::Pt => "Abrir no Terminal",
            Locale::Zh => "在终端中打开",
            Locale::Ja => "ターミナルで開く",
        }
    }

    pub fn act_select_all(&self) -> &'static str {
        match self.locale {
            Locale::En => "Select All",
            Locale::Cs => "Vybrat vše",
            Locale::De => "Alle auswählen",
            Locale::Es => "Seleccionar todo",
            Locale::Fr => "Tout sélectionner",
            Locale::It => "Seleziona tutto",
            Locale::Pl => "Zaznacz wszystko",
            Locale::Pt => "Selecionar tudo",
            Locale::Zh => "全选",
            Locale::Ja => "すべて選択",
        }
    }

    pub fn act_compress(&self) -> &'static str {
        match self.locale {
            Locale::En => "Compress to Archive...",
            Locale::Cs => "Zabalit do archivu...",
            Locale::De => "Komprimieren...",
            Locale::Es => "Comprimir archivo...",
            Locale::Fr => "Compresser l'archive...",
            Locale::It => "Comprimi archivio...",
            Locale::Pl => "Spakuj do archiwum...",
            Locale::Pt => "Comprimir arquivo...",
            Locale::Zh => "压缩到归档...",
            Locale::Ja => "アーカイブに圧縮...",
        }
    }

    pub fn act_extract(&self) -> &'static str {
        match self.locale {
            Locale::En => "Extract Archive...",
            Locale::Cs => "Rozbalit archiv...",
            Locale::De => "Entpacken...",
            Locale::Es => "Extraer archivo...",
            Locale::Fr => "Extraire l'archive...",
            Locale::It => "Estrai archivio...",
            Locale::Pl => "Wypakuj archiwum...",
            Locale::Pt => "Extrair arquivo...",
            Locale::Zh => "解压归档...",
            Locale::Ja => "アーカイブを展開...",
        }
    }

    // --- Pane & Table Headers ---
    pub fn local_label(&self) -> &'static str {
        match self.locale {
            Locale::En => "Local",
            Locale::Cs => "Lokální",
            Locale::De => "Lokal",
            Locale::Es => "Local",
            Locale::Fr => "Local",
            Locale::It => "Locale",
            Locale::Pl => "Lokalny",
            Locale::Pt => "Local",
            Locale::Zh => "本地",
            Locale::Ja => "ローカル",
        }
    }

    pub fn col_name(&self) -> &'static str {
        match self.locale {
            Locale::En => "Name",
            Locale::Cs => "Název",
            Locale::De => "Name",
            Locale::Es => "Nombre",
            Locale::Fr => "Nom",
            Locale::It => "Nome",
            Locale::Pl => "Nazwa",
            Locale::Pt => "Nome",
            Locale::Zh => "名称",
            Locale::Ja => "名前",
        }
    }

    pub fn col_size(&self) -> &'static str {
        match self.locale {
            Locale::En => "Size",
            Locale::Cs => "Velikost",
            Locale::De => "Größe",
            Locale::Es => "Tamaño",
            Locale::Fr => "Taille",
            Locale::It => "Dimensione",
            Locale::Pl => "Rozmiar",
            Locale::Pt => "Tamanho",
            Locale::Zh => "大小",
            Locale::Ja => "サイズ",
        }
    }

    pub fn col_modified(&self) -> &'static str {
        match self.locale {
            Locale::En => "Modified",
            Locale::Cs => "Změněno",
            Locale::De => "Geändert",
            Locale::Es => "Modificado",
            Locale::Fr => "Modifié",
            Locale::It => "Modificato",
            Locale::Pl => "Zmodyfikowano",
            Locale::Pt => "Modificado",
            Locale::Zh => "修改时间",
            Locale::Ja => "変更日",
        }
    }

    pub fn col_permissions(&self) -> &'static str {
        match self.locale {
            Locale::En => "Permissions",
            Locale::Cs => "Práva",
            Locale::De => "Rechte",
            Locale::Es => "Permisos",
            Locale::Fr => "Droits",
            Locale::It => "Permessi",
            Locale::Pl => "Uprawnienia",
            Locale::Pt => "Permissões",
            Locale::Zh => "权限",
            Locale::Ja => "権限",
        }
    }

    pub fn folder_type_label(&self) -> &'static str {
        match self.locale {
            Locale::En => "Folder",
            Locale::Cs => "Složka",
            Locale::De => "Ordner",
            Locale::Es => "Carpeta",
            Locale::Fr => "Dossier",
            Locale::It => "Cartella",
            Locale::Pl => "Folder",
            Locale::Pt => "Pasta",
            Locale::Zh => "文件夹",
            Locale::Ja => "フォルダ",
        }
    }

    pub fn file_type_label(&self) -> &'static str {
        match self.locale {
            Locale::En => "File",
            Locale::Cs => "Soubor",
            Locale::De => "Datei",
            Locale::Es => "Archivo",
            Locale::Fr => "Fichier",
            Locale::It => "File",
            Locale::Pl => "Plik",
            Locale::Pt => "Arquivo",
            Locale::Zh => "文件",
            Locale::Ja => "ファイル",
        }
    }

    pub fn symlink_type_label(&self) -> &'static str {
        match self.locale {
            Locale::En => "Symbolic Link",
            Locale::Cs => "Symbolický odkaz",
            Locale::De => "Symbolischer Link",
            Locale::Es => "Enlace simbólico",
            Locale::Fr => "Lien symbolique",
            Locale::It => "Collegamento simbolico",
            Locale::Pl => "Dowiązanie symboliczne",
            Locale::Pt => "Link simbólico",
            Locale::Zh => "符号链接",
            Locale::Ja => "シンボリックリンク",
        }
    }

    pub fn tooltip_type(&self) -> &'static str {
        match self.locale {
            Locale::En => "Type",
            Locale::Cs => "Typ",
            Locale::De => "Typ",
            Locale::Es => "Tipo",
            Locale::Fr => "Type",
            Locale::It => "Tipo",
            Locale::Pl => "Typ",
            Locale::Pt => "Tipo",
            Locale::Zh => "类型",
            Locale::Ja => "種類",
        }
    }

    pub fn tooltip_path(&self) -> &'static str {
        match self.locale {
            Locale::En => "Path",
            Locale::Cs => "Cesta",
            Locale::De => "Pfad",
            Locale::Es => "Ruta",
            Locale::Fr => "Chemin",
            Locale::It => "Percorso",
            Locale::Pl => "Ścieżka",
            Locale::Pt => "Caminho",
            Locale::Zh => "路径",
            Locale::Ja => "パス",
        }
    }

    pub fn tooltip_owner(&self) -> &'static str {
        match self.locale {
            Locale::En => "Owner",
            Locale::Cs => "Vlastník",
            Locale::De => "Eigentümer",
            Locale::Es => "Propietario",
            Locale::Fr => "Propriétaire",
            Locale::It => "Proprietario",
            Locale::Pl => "Właściciel",
            Locale::Pt => "Proprietário",
            Locale::Zh => "所有者",
            Locale::Ja => "所有者",
        }
    }

    pub fn tooltip_created(&self) -> &'static str {
        match self.locale {
            Locale::En => "Created",
            Locale::Cs => "Vytvořeno",
            Locale::De => "Erstellt",
            Locale::Es => "Creado",
            Locale::Fr => "Créé",
            Locale::It => "Creato",
            Locale::Pl => "Utworzono",
            Locale::Pt => "Criado",
            Locale::Zh => "创建时间",
            Locale::Ja => "作成日",
        }
    }

    pub fn status_counts(&self, dirs: usize, files: usize, selected: usize, selected_size: u64) -> String {
        let size_str = crate::model::format_bytes(selected_size);
        match self.locale {
            Locale::En => {
                if selected > 0 {
                    format!("{} folders, {} files ({} selected: {})", dirs, files, selected, size_str)
                } else {
                    format!("{} folders, {} files", dirs, files)
                }
            }
            Locale::Cs => {
                if selected > 0 {
                    format!("{} složek, {} souborů ({} vybráno: {})", dirs, files, selected, size_str)
                } else {
                    format!("{} složek, {} souborů", dirs, files)
                }
            }
            Locale::De => {
                if selected > 0 {
                    format!("{} Ordner, {} Dateien ({} ausgewählt: {})", dirs, files, selected, size_str)
                } else {
                    format!("{} Ordner, {} Dateien", dirs, files)
                }
            }
            Locale::Es => {
                if selected > 0 {
                    format!("{} carpetas, {} archivos ({} seleccionados: {})", dirs, files, selected, size_str)
                } else {
                    format!("{} carpetas, {} archivos", dirs, files)
                }
            }
            Locale::Fr => {
                if selected > 0 {
                    format!("{} dossiers, {} fichiers ({} sélectionnés: {})", dirs, files, selected, size_str)
                } else {
                    format!("{} dossiers, {} fichiers", dirs, files)
                }
            }
            Locale::It => {
                if selected > 0 {
                    format!("{} cartelle, {} file ({} selezionati: {})", dirs, files, selected, size_str)
                } else {
                    format!("{} cartelle, {} file", dirs, files)
                }
            }
            Locale::Pl => {
                if selected > 0 {
                    format!("{} folderów, {} plików ({} zaznaczono: {})", dirs, files, selected, size_str)
                } else {
                    format!("{} folderów, {} plików", dirs, files)
                }
            }
            Locale::Pt => {
                if selected > 0 {
                    format!("{} pastas, {} arquivos ({} selecionados: {})", dirs, files, selected, size_str)
                } else {
                    format!("{} pastas, {} arquivos", dirs, files)
                }
            }
            Locale::Zh => {
                if selected > 0 {
                    format!("{} 个文件夹，{} 个文件（已选 {}: {}）", dirs, files, selected, size_str)
                } else {
                    format!("{} 个文件夹，{} 个文件", dirs, files)
                }
            }
            Locale::Ja => {
                if selected > 0 {
                    format!("{} 個のフォルダ、{} 個のファイル（{} 選択: {}）", dirs, files, selected, size_str)
                } else {
                    format!("{} 個のフォルダ、{} 個のファイル", dirs, files)
                }
            }
        }
    }

    pub fn filter_placeholder(&self) -> &'static str {
        match self.locale {
            Locale::En => "Filter current folder...",
            Locale::Cs => "Filtrovat aktuální složku...",
            Locale::De => "Aktuellen Ordner filtern...",
            Locale::Es => "Filtrar carpeta actual...",
            Locale::Fr => "Filtrer le dossier actuel...",
            Locale::It => "Filtra cartella corrente...",
            Locale::Pl => "Filtruj bieżący katalog...",
            Locale::Pt => "Filtrar pasta atual...",
            Locale::Zh => "过滤当前文件夹...",
            Locale::Ja => "現在のフォルダを検索...",
        }
    }

    // --- Transfer Queue ---
    pub fn transfer_queue_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Transfer Queue",
            Locale::Cs => "Fronta přenosů",
            Locale::De => "Warteschlange",
            Locale::Es => "Cola de transferencias",
            Locale::Fr => "File d'attente",
            Locale::It => "Coda trasferimenti",
            Locale::Pl => "Kolejka transferu",
            Locale::Pt => "Fila de transferências",
            Locale::Zh => "传输队列",
            Locale::Ja => "転送キュー",
        }
    }

    pub fn transfer_uploading(&self) -> &'static str {
        match self.locale {
            Locale::En => "Uploading",
            Locale::Cs => "Nahrávání",
            Locale::De => "Hochladen",
            Locale::Es => "Subiendo",
            Locale::Fr => "Téléversement",
            Locale::It => "Caricamento",
            Locale::Pl => "Wysyłanie",
            Locale::Pt => "Enviando",
            Locale::Zh => "上传中",
            Locale::Ja => "アップロード中",
        }
    }

    pub fn transfer_downloading(&self) -> &'static str {
        match self.locale {
            Locale::En => "Downloading",
            Locale::Cs => "Stahování",
            Locale::De => "Herunterladen",
            Locale::Es => "Descargando",
            Locale::Fr => "Téléchargement",
            Locale::It => "Scaricamento",
            Locale::Pl => "Pobieranie",
            Locale::Pt => "Baixando",
            Locale::Zh => "下载中",
            Locale::Ja => "ダウンロード中",
        }
    }

    pub fn transfer_completed(&self) -> &'static str {
        match self.locale {
            Locale::En => "Completed",
            Locale::Cs => "Dokončeno",
            Locale::De => "Abgeschlossen",
            Locale::Es => "Completado",
            Locale::Fr => "Terminé",
            Locale::It => "Completato",
            Locale::Pl => "Ukończono",
            Locale::Pt => "Concluído",
            Locale::Zh => "已完成",
            Locale::Ja => "完了",
        }
    }

    pub fn transfer_queued(&self) -> &'static str {
        match self.locale {
            Locale::En => "Queued",
            Locale::Cs => "Ve frontě",
            Locale::De => "In Warteschlange",
            Locale::Es => "En cola",
            Locale::Fr => "En attente",
            Locale::It => "In coda",
            Locale::Pl => "W kolejce",
            Locale::Pt => "Na fila",
            Locale::Zh => "等待中",
            Locale::Ja => "待機中",
        }
    }

    pub fn modal_transfer_error_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "File Transfer Error",
            Locale::Cs => "Chyba přenosu souboru",
            Locale::De => "Dateiübertragungsfehler",
            Locale::Es => "Error de transferencia de archivo",
            Locale::Fr => "Erreur de transfert de fichier",
            Locale::It => "Errore di trasferimento file",
            Locale::Pl => "Błąd transferu pliku",
            Locale::Pt => "Erro na transferência de arquivo",
            Locale::Zh => "文件传输错误",
            Locale::Ja => "ファイル転送エラー",
        }
    }

    pub fn transfer_error_question(&self) -> &'static str {
        match self.locale {
            Locale::En => "What would you like to do?",
            Locale::Cs => "Jak si přejete pokračovat?",
            Locale::De => "Wie möchten Sie fortfahren?",
            Locale::Es => "¿Qué desea hacer?",
            Locale::Fr => "Que souhaitez-vous faire ?",
            Locale::It => "Come desideri procedere?",
            Locale::Pl => "Co chcesz zrobić?",
            Locale::Pt => "O que você deseja fazer?",
            Locale::Zh => "您想如何处理？",
            Locale::Ja => "どうしますか？",
        }
    }

    pub fn label_file(&self) -> &'static str {
        match self.locale {
            Locale::En => "File",
            Locale::Cs => "Soubor",
            Locale::De => "Datei",
            Locale::Es => "Archivo",
            Locale::Fr => "Fichier",
            Locale::It => "File",
            Locale::Pl => "Plik",
            Locale::Pt => "Arquivo",
            Locale::Zh => "文件",
            Locale::Ja => "ファイル",
        }
    }

    pub fn label_source(&self) -> &'static str {
        match self.locale {
            Locale::En => "Source",
            Locale::Cs => "Zdroj",
            Locale::De => "Quelle",
            Locale::Es => "Origen",
            Locale::Fr => "Source",
            Locale::It => "Origine",
            Locale::Pl => "Źródło",
            Locale::Pt => "Origem",
            Locale::Zh => "源",
            Locale::Ja => "ソース",
        }
    }

    pub fn label_target(&self) -> &'static str {
        match self.locale {
            Locale::En => "Target",
            Locale::Cs => "Cíl",
            Locale::De => "Ziel",
            Locale::Es => "Destino",
            Locale::Fr => "Cible",
            Locale::It => "Destinazione",
            Locale::Pl => "Cel",
            Locale::Pt => "Destino",
            Locale::Zh => "目标",
            Locale::Ja => "ターゲット",
        }
    }

    pub fn label_error(&self) -> &'static str {
        match self.locale {
            Locale::En => "Error",
            Locale::Cs => "Chyba",
            Locale::De => "Fehler",
            Locale::Es => "Error",
            Locale::Fr => "Erreur",
            Locale::It => "Errore",
            Locale::Pl => "Błąd",
            Locale::Pt => "Erro",
            Locale::Zh => "错误",
            Locale::Ja => "エラー",
        }
    }

    pub fn btn_retry(&self) -> &'static str {
        match self.locale {
            Locale::En => "Retry",
            Locale::Cs => "Zkusit znovu",
            Locale::De => "Wiederholen",
            Locale::Es => "Reintentar",
            Locale::Fr => "Réessayer",
            Locale::It => "Riprova",
            Locale::Pl => "Ponów",
            Locale::Pt => "Tentar novamente",
            Locale::Zh => "重试",
            Locale::Ja => "再試行",
        }
    }

    pub fn btn_skip(&self) -> &'static str {
        match self.locale {
            Locale::En => "Skip",
            Locale::Cs => "Přeskočit",
            Locale::De => "Überspringen",
            Locale::Es => "Omitir",
            Locale::Fr => "Ignorer",
            Locale::It => "Salta",
            Locale::Pl => "Pomiń",
            Locale::Pt => "Ignorar",
            Locale::Zh => "跳过",
            Locale::Ja => "スキップ",
        }
    }

    pub fn btn_skip_all(&self) -> &'static str {
        match self.locale {
            Locale::En => "Skip All",
            Locale::Cs => "Přeskočit vše",
            Locale::De => "Alle überspringen",
            Locale::Es => "Omitir todo",
            Locale::Fr => "Tout ignorer",
            Locale::It => "Salta tutti",
            Locale::Pl => "Pomiń wszystko",
            Locale::Pt => "Ignorar tudo",
            Locale::Zh => "全部跳过",
            Locale::Ja => "すべてスキップ",
        }
    }

    pub fn btn_abort_transfer(&self) -> &'static str {
        match self.locale {
            Locale::En => "Cancel Transfer",
            Locale::Cs => "Zrušit přenos",
            Locale::De => "Übertragung abbrechen",
            Locale::Es => "Cancelar transferencia",
            Locale::Fr => "Annuler le transfert",
            Locale::It => "Annulla trasferimento",
            Locale::Pl => "Anuluj transfer",
            Locale::Pt => "Cancelar transferência",
            Locale::Zh => "取消传输",
            Locale::Ja => "転送を中止",
        }
    }

    pub fn modal_disconnect_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Disconnect Session?",
            Locale::Cs => "Odpojit relaci?",
            Locale::De => "Sitzung trennen?",
            Locale::Es => "¿Desconectar sesión?",
            Locale::Fr => "Déconnecter la session ?",
            Locale::It => "Disconnettere la sessione?",
            Locale::Pl => "Rozłączyć sesję?",
            Locale::Pt => "Desconectar sessão?",
            Locale::Zh => "断开会话？",
            Locale::Ja => "セッションを切断しますか？",
        }
    }

    pub fn modal_disconnect_message(&self) -> &'static str {
        match self.locale {
            Locale::En => "A file transfer is still in progress. Disconnecting will abort the active transfer. Do you really want to disconnect?",
            Locale::Cs => "Stále probíhá přenos souborů. Odpojením se probíhající přenos přeruší. Opravdu se chcete odpojit?",
            Locale::De => "Eine Dateiübertragung läuft noch. Durch das Trennen wird die aktive Übertragung abgebrochen. Möchten Sie wirklich trennen?",
            Locale::Es => "Aún hay una transferencia en curso. Al desconectar se cancelará la transferencia activa. ¿Realmente desea desconectar?",
            Locale::Fr => "Un transfert de fichiers est toujours en cours. La déconnexion interrompra le transfert actif. Voulez-vous vraiment vous déconnecter ?",
            Locale::It => "Un trasferimento di file è ancora in corso. La disconnessione interromperà il trasferimento attivo. Vuoi davvero disconnetterti?",
            Locale::Pl => "Transfer plików nadal trwa. Rozłączenie przerwie aktywny transfer. Czy na pewno chcesz się rozłączyć?",
            Locale::Pt => "Uma transferência de arquivos ainda está em andamento. Desconectar irá abortar a transferência ativa. Deseja realmente desconectar?",
            Locale::Zh => "文件传输仍在进行中。断开连接将中止当前传输。确定要断开连接吗？",
            Locale::Ja => "ファイル転送が進行中です。切断すると現在の転送が中止されます。本当に切断しますか？",
        }
    }

    pub fn btn_stay_connected(&self) -> &'static str {
        match self.locale {
            Locale::En => "Stay Connected",
            Locale::Cs => "Zůstat připojen",
            Locale::De => "Verbunden bleiben",
            Locale::Es => "Seguir conectado",
            Locale::Fr => "Rester connecté",
            Locale::It => "Rimani connesso",
            Locale::Pl => "Pozostań połączony",
            Locale::Pt => "Permanecer conectado",
            Locale::Zh => "保持连接",
            Locale::Ja => "接続を維持",
        }
    }

    pub fn btn_disconnect_abort(&self) -> &'static str {
        match self.locale {
            Locale::En => "Disconnect & Abort",
            Locale::Cs => "Odpojit a přerušit",
            Locale::De => "Trennen & Abbrechen",
            Locale::Es => "Desconectar y abortar",
            Locale::Fr => "Déconnecter et annuler",
            Locale::It => "Disconnetti e interrompi",
            Locale::Pl => "Rozłącz i przerwij",
            Locale::Pt => "Desconectar e abortar",
            Locale::Zh => "断开并中止",
            Locale::Ja => "切断して中止",
        }
    }

    pub fn modal_overwrite_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "File Already Exists",
            Locale::Cs => "Soubor již existuje",
            Locale::De => "Datei existiert bereits",
            Locale::Es => "El archivo ya existe",
            Locale::Fr => "Le fichier existe déjà",
            Locale::It => "Il file esiste già",
            Locale::Pl => "Plik już istnieje",
            Locale::Pt => "O arquivo já existe",
            Locale::Zh => "文件已存在",
            Locale::Ja => "ファイルは既に存在します",
        }
    }

    pub fn modal_overwrite_question(&self) -> &'static str {
        match self.locale {
            Locale::En => "The target file already exists. What would you like to do?",
            Locale::Cs => "Cílový soubor již existuje. Co chcete udělat?",
            Locale::De => "Die Zieldatei existiert bereits. Was möchten Sie tun?",
            Locale::Es => "El archivo de destino ya existe. ¿Qué desea hacer?",
            Locale::Fr => "Le fichier cible existe déjà. Que souhaitez-vous faire ?",
            Locale::It => "Il file di destinazione esiste già. Cosa vuoi fare?",
            Locale::Pl => "Plik docelowy już istnieje. Co chcesz zrobić?",
            Locale::Pt => "O arquivo de destino já existe. O que você deseja fazer?",
            Locale::Zh => "目标文件已存在。您想如何处理？",
            Locale::Ja => "保存先のファイルは既に存在します。どうしますか？",
        }
    }

    pub fn btn_overwrite(&self) -> &'static str {
        match self.locale {
            Locale::En => "Overwrite",
            Locale::Cs => "Přepsat",
            Locale::De => "Überschreiben",
            Locale::Es => "Sobrescribir",
            Locale::Fr => "Écraser",
            Locale::It => "Sovrascrivi",
            Locale::Pl => "Nadpisz",
            Locale::Pt => "Sobrescrever",
            Locale::Zh => "覆盖",
            Locale::Ja => "上書き",
        }
    }

    pub fn btn_overwrite_all(&self) -> &'static str {
        match self.locale {
            Locale::En => "Overwrite All",
            Locale::Cs => "Přepsat vše",
            Locale::De => "Alle überschreiben",
            Locale::Es => "Sobrescribir todo",
            Locale::Fr => "Tout écraser",
            Locale::It => "Sovrascrivi tutto",
            Locale::Pl => "Nadpisz wszystko",
            Locale::Pt => "Sobrescrever tudo",
            Locale::Zh => "全部覆盖",
            Locale::Ja => "すべて上書き",
        }
    }

    pub fn btn_show_log(&self) -> &'static str {
        match self.locale {
            Locale::En => "Show Log",
            Locale::Cs => "Zobrazit log",
            Locale::De => "Log anzeigen",
            Locale::Es => "Mostrar registro",
            Locale::Fr => "Afficher le journal",
            Locale::It => "Mostra registro",
            Locale::Pl => "Pokaż dziennik",
            Locale::Pt => "Mostrar registro",
            Locale::Zh => "显示日志",
            Locale::Ja => "ログを表示",
        }
    }

    pub fn btn_hide_log(&self) -> &'static str {
        match self.locale {
            Locale::En => "Hide Log",
            Locale::Cs => "Skrýt log",
            Locale::De => "Log ausblenden",
            Locale::Es => "Ocultar registro",
            Locale::Fr => "Masquer le journal",
            Locale::It => "Nascondi registro",
            Locale::Pl => "Ukryj dziennik",
            Locale::Pt => "Ocultar registro",
            Locale::Zh => "隐藏日志",
            Locale::Ja => "ログを非表示",
        }
    }

    // --- Modals & Buttons ---
    pub fn modal_site_manager_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Connection Manager",
            Locale::Cs => "Správce spojení",
            Locale::De => "Verbindungsmanager",
            Locale::Es => "Gestor de conexiones",
            Locale::Fr => "Gestionnaire de connexions",
            Locale::It => "Gestione connessioni",
            Locale::Pl => "Menedżer połączeń",
            Locale::Pt => "Gerenciador de conexões",
            Locale::Zh => "站点管理器",
            Locale::Ja => "接続マネージャー",
        }
    }

    pub fn modal_site_manager_subtitle(&self) -> &'static str {
        match self.locale {
            Locale::En => "Saved SFTP, SCP and FTP servers",
            Locale::Cs => "Uložené SFTP, SCP a FTP servery",
            Locale::De => "Gespeicherte SFTP-, SCP- und FTP-Server",
            Locale::Es => "Servidores SFTP, SCP y FTP guardados",
            Locale::Fr => "Serveurs SFTP, SCP et FTP enregistrés",
            Locale::It => "Server SFTP, SCP e FTP salvati",
            Locale::Pl => "Zapisane serwery SFTP, SCP i FTP",
            Locale::Pt => "Servidores SFTP, SCP e FTP salvos",
            Locale::Zh => "已保存的 SFTP、SCP 和 FTP 服务器",
            Locale::Ja => "保存された SFTP、SCP、FTP サーバー",
        }
    }

    pub fn placeholder_search_sites(&self) -> &'static str {
        match self.locale {
            Locale::En => "Search server or host...",
            Locale::Cs => "Hledat server nebo hostitele...",
            Locale::De => "Server oder Host suchen...",
            Locale::Es => "Buscar servidor o host...",
            Locale::Fr => "Rechercher serveur ou hôte...",
            Locale::It => "Cerca server o host...",
            Locale::Pl => "Szukaj serwera lub hosta...",
            Locale::Pt => "Buscar servidor ou host...",
            Locale::Zh => "搜索服务器或主机...",
            Locale::Ja => "サーバーまたはホストを検索...",
        }
    }

    pub fn btn_new_server(&self) -> &'static str {
        match self.locale {
            Locale::En => "+ New Server",
            Locale::Cs => "+ Nový server",
            Locale::De => "+ Neuer Server",
            Locale::Es => "+ Nuevo servidor",
            Locale::Fr => "+ Nouveau serveur",
            Locale::It => "+ Nuovo server",
            Locale::Pl => "+ Nowy serwer",
            Locale::Pt => "+ Novo servidor",
            Locale::Zh => "+ 新建服务器",
            Locale::Ja => "+ 新規サーバー",
        }
    }

    pub fn label_initial_remote_path(&self) -> &'static str {
        match self.locale {
            Locale::En => "Default Remote Directory (optional):",
            Locale::Cs => "Výchozí vzdálená složka (volitelné):",
            Locale::De => "Startverzeichnis (optional):",
            Locale::Es => "Directorio remoto inicial (opcional):",
            Locale::Fr => "Répertoire distant initial (optionnel) :",
            Locale::It => "Cartella remota iniziale (opzionale):",
            Locale::Pl => "Początkowy katalog zdalny (opcjonalnie):",
            Locale::Pt => "Diretório remoto inicial (opcional):",
            Locale::Zh => "初始远程目录 (可选):",
            Locale::Ja => "初期リモートディレクトリ (任意):",
        }
    }

    pub fn label_max_connections_short(&self) -> &'static str {
        match self.locale {
            Locale::En => "Max. Transfers:",
            Locale::Cs => "Max. přenosů:",
            Locale::De => "Max. Übertragungen:",
            Locale::Es => "Transf. máx.:",
            Locale::Fr => "Transferts max. :",
            Locale::It => "Trasferimenti max:",
            Locale::Pl => "Maks. transferów:",
            Locale::Pt => "Transf. máx.:",
            Locale::Zh => "最大并发传输:",
            Locale::Ja => "最大転送数:",
        }
    }

    pub fn btn_toggle_show_pass(&self) -> &'static str {
        match self.locale {
            Locale::En => "Show",
            Locale::Cs => "Zobrazit",
            Locale::De => "Anzeigen",
            Locale::Es => "Mostrar",
            Locale::Fr => "Afficher",
            Locale::It => "Mostra",
            Locale::Pl => "Pokaż",
            Locale::Pt => "Mostrar",
            Locale::Zh => "显示",
            Locale::Ja => "表示",
        }
    }

    pub fn btn_toggle_hide_pass(&self) -> &'static str {
        match self.locale {
            Locale::En => "Hide",
            Locale::Cs => "Skrýt",
            Locale::De => "Ausblenden",
            Locale::Es => "Ocultar",
            Locale::Fr => "Masquer",
            Locale::It => "Nascondi",
            Locale::Pl => "Ukryj",
            Locale::Pt => "Ocultar",
            Locale::Zh => "隐藏",
            Locale::Ja => "非表示",
        }
    }

    pub fn no_matching_sites(&self) -> &'static str {
        match self.locale {
            Locale::En => "No matching servers found",
            Locale::Cs => "Nenalezeny žádné servery",
            Locale::De => "Keine passenden Server gefunden",
            Locale::Es => "No se encontraron servidores coincidentes",
            Locale::Fr => "Aucun serveur correspondant",
            Locale::It => "Nessun server corrispondente trovato",
            Locale::Pl => "Nie znaleziono pasujących serwerów",
            Locale::Pt => "Nenhum servidor correspondente",
            Locale::Zh => "未找到匹配的服务器",
            Locale::Ja => "一致するサーバーが見つかりません",
        }
    }

    pub fn label_protocol(&self) -> &'static str {
        match self.locale {
            Locale::En => "Protocol",
            Locale::Cs => "Protokol",
            Locale::De => "Protokoll",
            Locale::Es => "Protocolo",
            Locale::Fr => "Protocole",
            Locale::It => "Protocollo",
            Locale::Pl => "Protokół",
            Locale::Pt => "Protocolo",
            Locale::Zh => "协议",
            Locale::Ja => "プロトコル",
        }
    }

    pub fn label_host(&self) -> &'static str {
        match self.locale {
            Locale::En => "Host:",
            Locale::Cs => "Hostitel:",
            Locale::De => "Host:",
            Locale::Es => "Servidor:",
            Locale::Fr => "Hôte:",
            Locale::It => "Host:",
            Locale::Pl => "Host:",
            Locale::Pt => "Host:",
            Locale::Zh => "主机:",
            Locale::Ja => "ホスト:",
        }
    }

    pub fn label_port(&self) -> &'static str {
        match self.locale {
            Locale::En => "Port:",
            Locale::Cs => "Port:",
            Locale::De => "Port:",
            Locale::Es => "Puerto:",
            Locale::Fr => "Port:",
            Locale::It => "Porta:",
            Locale::Pl => "Port:",
            Locale::Pt => "Porta:",
            Locale::Zh => "端口:",
            Locale::Ja => "ポート:",
        }
    }

    pub fn label_user(&self) -> &'static str {
        match self.locale {
            Locale::En => "User:",
            Locale::Cs => "Uživatel:",
            Locale::De => "Benutzer:",
            Locale::Es => "Usuario:",
            Locale::Fr => "Utilisateur:",
            Locale::It => "Utente:",
            Locale::Pl => "Użytkownik:",
            Locale::Pt => "Usuário:",
            Locale::Zh => "用户:",
            Locale::Ja => "ユーザー:",
        }
    }

    pub fn label_password(&self) -> &'static str {
        match self.locale {
            Locale::En => "Password:",
            Locale::Cs => "Heslo:",
            Locale::De => "Passwort:",
            Locale::Es => "Contraseña:",
            Locale::Fr => "Mot de passe:",
            Locale::It => "Password:",
            Locale::Pl => "Hasło:",
            Locale::Pt => "Senha:",
            Locale::Zh => "密码:",
            Locale::Ja => "パスワード:",
        }
    }

    pub fn label_max_connections(&self) -> &'static str {
        match self.locale {
            Locale::En => "Max Connections:",
            Locale::Cs => "Max. spojení:",
            Locale::De => "Max. Verbindungen:",
            Locale::Es => "Conexiones máx.:",
            Locale::Fr => "Connexions max.:",
            Locale::It => "Connessioni massime:",
            Locale::Pl => "Maks. połączeń:",
            Locale::Pt => "Conexões máx.:",
            Locale::Zh => "最大连接数:",
            Locale::Ja => "最大接続数:",
        }
    }

    pub fn transfers_section_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "TRANSFERS & CONCURRENT CONNECTIONS",
            Locale::Cs => "PŘENOSY A PARALELNÍ SPOJENÍ",
            Locale::De => "ÜBERTRAGUNGEN & PARALLELE VERBINDUNGEN",
            Locale::Es => "TRANSFERENCIAS Y CONEXIONES SIMULTÁNEAS",
            Locale::Fr => "TRANSFERTS ET CONNEXIONS SIMULTANÉES",
            Locale::It => "TRASFERIMENTI E CONNESSIONI SIMULTANEE",
            Locale::Pl => "TRANSFERY I POŁĄCZENIA RÓWNOLEGŁE",
            Locale::Pt => "TRANSFERÊNCIAS E CONEXÕES SIMULTÂNEAS",
            Locale::Zh => "传输与并发连接",
            Locale::Ja => "転送と並行接続",
        }
    }

    pub fn max_concurrent_desc(&self) -> &'static str {
        match self.locale {
            Locale::En => "Default number of parallel file transfers (1–10)",
            Locale::Cs => "Výchozí počet paralelních přenosů souborů (1–10)",
            Locale::De => "Standardanzahl paralleler Dateiübertragungen (1–10)",
            Locale::Es => "Número predeterminado de transferencias de archivos en paralelo (1–10)",
            Locale::Fr => "Nombre par défaut de transferts de fichiers en parallèle (1–10)",
            Locale::It => "Numero predefinito di trasferimenti file paralleli (1–10)",
            Locale::Pl => "Domyślna liczba równoległych transferów plików (1–10)",
            Locale::Pt => "Número padrão de transferências paralelas de arquivos (1–10)",
            Locale::Zh => "默认并发文件传输数 (1–10)",
            Locale::Ja => "デフォルトの並行ファイル転送数 (1–10)",
        }
    }

    pub fn label_environment(&self) -> &'static str {
        match self.locale {
            Locale::En => "Color:",
            Locale::Cs => "Barva:",
            Locale::De => "Farbe:",
            Locale::Es => "Color:",
            Locale::Fr => "Couleur:",
            Locale::It => "Colore:",
            Locale::Pl => "Kolor:",
            Locale::Pt => "Cor:",
            Locale::Zh => "颜色:",
            Locale::Ja => "カラー:",
        }
    }

    pub fn environment_name(&self, color: u32) -> &'static str {
        match color {
            0xef4444 | 0xdc2626 => match self.locale {
                Locale::En => "Red",
                Locale::Cs => "Červená",
                Locale::De => "Rot",
                Locale::Es => "Rojo",
                Locale::Fr => "Rouge",
                Locale::It => "Rosso",
                Locale::Pl => "Czerwony",
                Locale::Pt => "Vermelho",
                Locale::Zh => "红色",
                Locale::Ja => "赤",
            },
            0xf59e0b | 0xea580c => match self.locale {
                Locale::En => "Orange",
                Locale::Cs => "Oranžová",
                Locale::De => "Orange",
                Locale::Es => "Naranja",
                Locale::Fr => "Orange",
                Locale::It => "Arancione",
                Locale::Pl => "Pomarańczowy",
                Locale::Pt => "Laranja",
                Locale::Zh => "橙色",
                Locale::Ja => "オレンジ",
            },
            0x2563eb | 0x3b82f6 => match self.locale {
                Locale::En => "Blue",
                Locale::Cs => "Modrá",
                Locale::De => "Blau",
                Locale::Es => "Azul",
                Locale::Fr => "Bleu",
                Locale::It => "Blu",
                Locale::Pl => "Niebieski",
                Locale::Pt => "Azul",
                Locale::Zh => "蓝色",
                Locale::Ja => "青",
            },
            0x10b981 | 0x059669 | 0x16a34a => match self.locale {
                Locale::En => "Green",
                Locale::Cs => "Zelená",
                Locale::De => "Grün",
                Locale::Es => "Verde",
                Locale::Fr => "Vert",
                Locale::It => "Verde",
                Locale::Pl => "Zielony",
                Locale::Pt => "Verde",
                Locale::Zh => "绿色",
                Locale::Ja => "緑",
            },
            0x8b5cf6 | 0x7c3aed => match self.locale {
                Locale::En => "Purple",
                Locale::Cs => "Fialová",
                Locale::De => "Lila",
                Locale::Es => "Morado",
                Locale::Fr => "Violet",
                Locale::It => "Viola",
                Locale::Pl => "Fioletowy",
                Locale::Pt => "Roxo",
                Locale::Zh => "紫色",
                Locale::Ja => "紫",
            },
            _ => match self.locale {
                Locale::En => "Custom",
                Locale::Cs => "Vlastní",
                Locale::De => "Benutzerdefiniert",
                Locale::Es => "Personalizado",
                Locale::Fr => "Personnalisé",
                Locale::It => "Personalizzato",
                Locale::Pl => "Niestandardowy",
                Locale::Pt => "Personalizado",
                Locale::Zh => "自定义",
                Locale::Ja => "カスタム",
            },
        }
    }

    pub fn btn_connect(&self) -> &'static str {
        match self.locale {
            Locale::En => "Connect",
            Locale::Cs => "Připojit",
            Locale::De => "Verbinden",
            Locale::Es => "Conectar",
            Locale::Fr => "Connexion",
            Locale::It => "Connetti",
            Locale::Pl => "Połącz",
            Locale::Pt => "Conectar",
            Locale::Zh => "连接",
            Locale::Ja => "接続",
        }
    }

    pub fn btn_connecting(&self) -> &'static str {
        match self.locale {
            Locale::En => "Connecting...",
            Locale::Cs => "Připojuji...",
            Locale::De => "Verbinde...",
            Locale::Es => "Conectando...",
            Locale::Fr => "Connexion...",
            Locale::It => "Connessione...",
            Locale::Pl => "Łączenie...",
            Locale::Pt => "Conectando...",
            Locale::Zh => "正在连接...",
            Locale::Ja => "接続中...",
        }
    }

    pub fn site_connecting_status(&self, host: &str, port: u16) -> String {
        match self.locale {
            Locale::En => format!("Connecting to {}:{}...", host, port),
            Locale::Cs => format!("Připojování k {}:{}...", host, port),
            Locale::De => format!("Verbindungsaufbau zu {}:{}...", host, port),
            Locale::Es => format!("Conectando a {}:{}...", host, port),
            Locale::Fr => format!("Connexion à {}:{}...", host, port),
            Locale::It => format!("Connessione a {}:{}...", host, port),
            Locale::Pl => format!("Nawiązywanie połączenia z {}:{}...", host, port),
            Locale::Pt => format!("Conectando a {}:{}...", host, port),
            Locale::Zh => format!("正在连接到 {}:{}...", host, port),
            Locale::Ja => format!("{}:{} に接続中...", host, port),
        }
    }

    pub fn btn_cancel(&self) -> &'static str {
        match self.locale {
            Locale::En => "Cancel",
            Locale::Cs => "Zrušit",
            Locale::De => "Abbrechen",
            Locale::Es => "Cancelar",
            Locale::Fr => "Annuler",
            Locale::It => "Annulla",
            Locale::Pl => "Anuluj",
            Locale::Pt => "Cancelar",
            Locale::Zh => "取消",
            Locale::Ja => "キャンセル",
        }
    }

    pub fn btn_save(&self) -> &'static str {
        match self.locale {
            Locale::En => "Save",
            Locale::Cs => "Uložit",
            Locale::De => "Speichern",
            Locale::Es => "Guardar",
            Locale::Fr => "Enregistrer",
            Locale::It => "Salva",
            Locale::Pl => "Zapisz",
            Locale::Pt => "Salvar",
            Locale::Zh => "保存",
            Locale::Ja => "保存",
        }
    }

    pub fn btn_create(&self) -> &'static str {
        match self.locale {
            Locale::En => "Create",
            Locale::Cs => "Vytvořit",
            Locale::De => "Erstellen",
            Locale::Es => "Crear",
            Locale::Fr => "Créer",
            Locale::It => "Crea",
            Locale::Pl => "Utwórz",
            Locale::Pt => "Criar",
            Locale::Zh => "创建",
            Locale::Ja => "作成",
        }
    }

    pub fn btn_delete(&self) -> &'static str {
        match self.locale {
            Locale::En => "Delete",
            Locale::Cs => "Smazat",
            Locale::De => "Löschen",
            Locale::Es => "Eliminar",
            Locale::Fr => "Supprimer",
            Locale::It => "Elimina",
            Locale::Pl => "Usuń",
            Locale::Pt => "Excluir",
            Locale::Zh => "删除",
            Locale::Ja => "削除",
        }
    }

    pub fn btn_run(&self) -> &'static str {
        match self.locale {
            Locale::En => "Start",
            Locale::Cs => "Spustit",
            Locale::De => "Starten",
            Locale::Es => "Iniciar",
            Locale::Fr => "Démarrer",
            Locale::It => "Avvia",
            Locale::Pl => "Start",
            Locale::Pt => "Iniciar",
            Locale::Zh => "开始",
            Locale::Ja => "開始",
        }
    }

    pub fn btn_start(&self) -> &'static str {
        self.btn_run()
    }

    pub fn btn_import_ssh(&self) -> &'static str {
        match self.locale {
            Locale::En => "Import SSH",
            Locale::Cs => "Importovat SSH",
            Locale::De => "SSH importieren",
            Locale::Es => "Importar SSH",
            Locale::Fr => "Importer SSH",
            Locale::It => "Importa SSH",
            Locale::Pl => "Importuj SSH",
            Locale::Pt => "Importar SSH",
            Locale::Zh => "导入 SSH",
            Locale::Ja => "SSHインポート",
        }
    }

    pub fn tooltip_import_ssh(&self) -> &'static str {
        match self.locale {
            Locale::En => "Import servers from ~/.ssh/config",
            Locale::Cs => "Importovat servery z ~/.ssh/config",
            Locale::De => "Server aus ~/.ssh/config importieren",
            Locale::Es => "Importar servidores desde ~/.ssh/config",
            Locale::Fr => "Importer des serveurs depuis ~/.ssh/config",
            Locale::It => "Importa server da ~/.ssh/config",
            Locale::Pl => "Importuj serwery z ~/.ssh/config",
            Locale::Pt => "Importar servidores de ~/.ssh/config",
            Locale::Zh => "从 ~/.ssh/config 导入服务器",
            Locale::Ja => "~/.ssh/config からサーバーをインポート",
        }
    }

    pub fn tooltip_new_server(&self) -> &'static str {
        match self.locale {
            Locale::En => "New server",
            Locale::Cs => "Nový server",
            Locale::De => "Neuer Server",
            Locale::Es => "Nuevo servidor",
            Locale::Fr => "Nouveau serveur",
            Locale::It => "Nuovo server",
            Locale::Pl => "Nowy serwer",
            Locale::Pt => "Novo servidor",
            Locale::Zh => "新建服务器",
            Locale::Ja => "新規サーバー",
        }
    }

    pub fn tooltip_new_folder(&self) -> &'static str {
        match self.locale {
            Locale::En => "New folder",
            Locale::Cs => "Nová složka",
            Locale::De => "Neuer Ordner",
            Locale::Es => "Nueva carpeta",
            Locale::Fr => "Nouveau dossier",
            Locale::It => "Nuova cartella",
            Locale::Pl => "Nowy folder",
            Locale::Pt => "Nova pasta",
            Locale::Zh => "新建文件夹",
            Locale::Ja => "新しいフォルダ",
        }
    }

    pub fn label_site_folder(&self) -> &'static str {
        match self.locale {
            Locale::En => "Folder",
            Locale::Cs => "Složka",
            Locale::De => "Ordner",
            Locale::Es => "Carpeta",
            Locale::Fr => "Dossier",
            Locale::It => "Cartella",
            Locale::Pl => "Folder",
            Locale::Pt => "Pasta",
            Locale::Zh => "文件夹",
            Locale::Ja => "フォルダ",
        }
    }

    pub fn tooltip_delete_site(&self) -> &'static str {
        match self.locale {
            Locale::En => "Delete selected server",
            Locale::Cs => "Smazat vybraný server",
            Locale::De => "Ausgewählten Server löschen",
            Locale::Es => "Eliminar servidor seleccionado",
            Locale::Fr => "Supprimer le serveur sélectionné",
            Locale::It => "Elimina il server selezionato",
            Locale::Pl => "Usuń wybrany serwer",
            Locale::Pt => "Excluir servidor selecionado",
            Locale::Zh => "删除选中的服务器",
            Locale::Ja => "選択したサーバーを削除",
        }
    }

    pub fn notice_ssh_config_not_found(&self) -> &'static str {
        match self.locale {
            Locale::En => "File ~/.ssh/config was not found.",
            Locale::Cs => "Soubor ~/.ssh/config nebyl nalezen.",
            Locale::De => "Datei ~/.ssh/config wurde nicht gefunden.",
            Locale::Es => "No se encontró el archivo ~/.ssh/config.",
            Locale::Fr => "Fichier ~/.ssh/config introuvable.",
            Locale::It => "File ~/.ssh/config non trovato.",
            Locale::Pl => "Nie znaleziono pliku ~/.ssh/config.",
            Locale::Pt => "Arquivo ~/.ssh/config não encontrado.",
            Locale::Zh => "未找到 ~/.ssh/config 文件。",
            Locale::Ja => "~/.ssh/config ファイルが見つかりません。",
        }
    }

    pub fn notice_ssh_config_no_hosts(&self) -> &'static str {
        match self.locale {
            Locale::En => "No host configurations found in ~/.ssh/config.",
            Locale::Cs => "V ~/.ssh/config nebyly nalezeny žádné servery.",
            Locale::De => "Keine Host-Konfigurationen in ~/.ssh/config gefunden.",
            Locale::Es => "No se encontraron configuraciones de host en ~/.ssh/config.",
            Locale::Fr => "Aucune configuration d'hôte trouvée dans ~/.ssh/config.",
            Locale::It => "Nessuna configurazione host trovata in ~/.ssh/config.",
            Locale::Pl => "Nie znaleziono konfiguracji hostów w ~/.ssh/config.",
            Locale::Pt => "Nenhuma configuração de host encontrada em ~/.ssh/config.",
            Locale::Zh => "在 ~/.ssh/config 中未找到有效的主机配置。",
            Locale::Ja => "~/.ssh/config にホスト設定が見つかりませんでした。",
        }
    }

    pub fn notice_ssh_config_imported(&self, count: usize) -> String {
        match self.locale {
            Locale::En => format!(
                "Successfully imported {} server{} from ~/.ssh/config",
                count,
                if count == 1 { "" } else { "s" }
            ),
            Locale::Cs => {
                if count == 1 {
                    "Úspěšně importován 1 server z ~/.ssh/config".to_string()
                } else if count < 5 {
                    format!("Úspěšně importovány {} servery z ~/.ssh/config", count)
                } else {
                    format!("Úspěšně importováno {} serverů z ~/.ssh/config", count)
                }
            }
            Locale::De => format!("{} Server erfolgreich aus ~/.ssh/config importiert", count),
            Locale::Es => format!(
                "{} servidor(es) importado(s) exitosamente desde ~/.ssh/config",
                count
            ),
            Locale::Fr => format!(
                "{} serveur(s) importé(s) avec succès depuis ~/.ssh/config",
                count
            ),
            Locale::It => format!("{} server importati con successo da ~/.ssh/config", count),
            Locale::Pl => {
                if count == 1 {
                    "Pomyślnie zaimportowano 1 serwer z ~/.ssh/config".to_string()
                } else if count < 5 {
                    format!("Pomyślnie zaimportowano {} serwery z ~/.ssh/config", count)
                } else {
                    format!("Pomyślnie zaimportowano {} serwerów z ~/.ssh/config", count)
                }
            }
            Locale::Pt => format!(
                "{} servidor(es) importado(s) com sucesso de ~/.ssh/config",
                count
            ),
            Locale::Zh => format!("成功从 ~/.ssh/config 导入 {} 个服务器", count),
            Locale::Ja => {
                format!("~/.ssh/config から {} 件のサーバーを正常にインポートしました", count)
            }
        }
    }

    pub fn notice_ssh_config_all_exist(&self, count: usize) -> String {
        match self.locale {
            Locale::En => format!(
                "All {} server{} from ~/.ssh/config already exist in your list",
                count,
                if count == 1 { "" } else { "s" }
            ),
            Locale::Cs => {
                if count == 1 {
                    "Server z ~/.ssh/config již máte v seznamu".to_string()
                } else {
                    format!("Všech {} serverů z ~/.ssh/config již máte v seznamu", count)
                }
            }
            Locale::De => format!(
                "Alle {} Server aus ~/.ssh/config sind bereits in Ihrer Liste",
                count
            ),
            Locale::Es => format!(
                "Todos los {} servidor(es) de ~/.ssh/config ya están en su lista",
                count
            ),
            Locale::Fr => format!(
                "Les {} serveur(s) de ~/.ssh/config sont déjà dans votre liste",
                count
            ),
            Locale::It => format!(
                "Tutti i {} server da ~/.ssh/config sono già nella tua lista",
                count
            ),
            Locale::Pl => format!(
                "Wszystkie {} serwery z ~/.ssh/config znajdują się już na Twojej liście",
                count
            ),
            Locale::Pt => format!(
                "Todos os {} servidor(es) de ~/.ssh/config já estão na sua lista",
                count
            ),
            Locale::Zh => format!("~/.ssh/config 中的所有 {} 个服务器已存在于您的列表中", count),
            Locale::Ja => format!(
                "~/.ssh/config の全 {} 件のサーバーはすでにリストに存在します",
                count
            ),
        }
    }

    pub fn modal_import_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Import Configuration & Servers",
            Locale::Cs => "Import konfigurace a serverů",
            Locale::De => "Konfiguration & Server importieren",
            Locale::Es => "Importar configuración y servidores",
            Locale::Fr => "Importer configuration et serveurs",
            Locale::It => "Importa configurazione e server",
            Locale::Pl => "Import konfiguracji i serwerów",
            Locale::Pt => "Importar configuração e servidores",
            Locale::Zh => "导入配置与服务器",
            Locale::Ja => "設定とサーバーのインポート",
        }
    }

    pub fn modal_export_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Export Configuration & Backup",
            Locale::Cs => "Export konfigurace a záloha",
            Locale::De => "Konfiguration & Backup exportieren",
            Locale::Es => "Exportar configuración y copia de seguridad",
            Locale::Fr => "Exporter la configuration et la sauvegarde",
            Locale::It => "Esporta configurazione e backup",
            Locale::Pl => "Eksport konfiguracji i kopii zapasowej",
            Locale::Pt => "Exportar configuração e backup",
            Locale::Zh => "导出配置与备份",
            Locale::Ja => "設定とバックアップのエクスポート",
        }
    }

    pub fn import_source_label(&self) -> &'static str {
        match self.locale {
            Locale::En => "Import source:",
            Locale::Cs => "Zdroj importu:",
            Locale::De => "Importquelle:",
            Locale::Es => "Origen de importación:",
            Locale::Fr => "Source d'importation :",
            Locale::It => "Sorgente di importazione:",
            Locale::Pl => "Źródło importu:",
            Locale::Pt => "Origem da importação:",
            Locale::Zh => "导入来源：",
            Locale::Ja => "インポート元：",
        }
    }

    pub fn import_source_ruster(&self) -> &'static str {
        match self.locale {
            Locale::En => "Ruster Backup (JSON)",
            Locale::Cs => "Záloha Rusteru (JSON)",
            Locale::De => "Ruster-Backup (JSON)",
            Locale::Es => "Copia de seguridad Ruster (JSON)",
            Locale::Fr => "Sauvegarde Ruster (JSON)",
            Locale::It => "Backup Ruster (JSON)",
            Locale::Pl => "Kopia zapasowa Ruster (JSON)",
            Locale::Pt => "Backup do Ruster (JSON)",
            Locale::Zh => "Ruster 备份文件 (JSON)",
            Locale::Ja => "Ruster バックアップ (JSON)",
        }
    }

    pub fn import_source_winscp(&self) -> &'static str {
        match self.locale {
            Locale::En => "WinSCP (WinSCP.ini / .reg with passwords)",
            Locale::Cs => "WinSCP (WinSCP.ini / .reg včetně hesel)",
            Locale::De => "WinSCP (WinSCP.ini / .reg inkl. Passwörter)",
            Locale::Es => "WinSCP (WinSCP.ini / .reg con contraseñas)",
            Locale::Fr => "WinSCP (WinSCP.ini / .reg avec mots de passe)",
            Locale::It => "WinSCP (WinSCP.ini / .reg con password)",
            Locale::Pl => "WinSCP (WinSCP.ini / .reg wraz z hasłami)",
            Locale::Pt => "WinSCP (WinSCP.ini / .reg com senhas)",
            Locale::Zh => "WinSCP (WinSCP.ini / .reg 包含密码)",
            Locale::Ja => "WinSCP (WinSCP.ini / .reg パスワード含む)",
        }
    }

    pub fn import_source_ssh(&self) -> &'static str {
        match self.locale {
            Locale::En => "OpenSSH Config (~/.ssh/config)",
            Locale::Cs => "OpenSSH konfigurace (~/.ssh/config)",
            Locale::De => "OpenSSH-Konfiguration (~/.ssh/config)",
            Locale::Es => "Configuración OpenSSH (~/.ssh/config)",
            Locale::Fr => "Configuration OpenSSH (~/.ssh/config)",
            Locale::It => "Configurazione OpenSSH (~/.ssh/config)",
            Locale::Pl => "Konfiguracja OpenSSH (~/.ssh/config)",
            Locale::Pt => "Configuração OpenSSH (~/.ssh/config)",
            Locale::Zh => "OpenSSH 配置文件 (~/.ssh/config)",
            Locale::Ja => "OpenSSH 設定 (~/.ssh/config)",
        }
    }

    pub fn btn_browse(&self) -> &'static str {
        match self.locale {
            Locale::En => "Browse...",
            Locale::Cs => "Procházet...",
            Locale::De => "Durchsuchen...",
            Locale::Es => "Examinar...",
            Locale::Fr => "Parcourir...",
            Locale::It => "Sfoglia...",
            Locale::Pl => "Przeglądaj...",
            Locale::Pt => "Procurar...",
            Locale::Zh => "浏览...",
            Locale::Ja => "参照...",
        }
    }

    pub fn btn_import_action(&self) -> &'static str {
        match self.locale {
            Locale::En => "Import",
            Locale::Cs => "Importovat",
            Locale::De => "Importieren",
            Locale::Es => "Importar",
            Locale::Fr => "Importer",
            Locale::It => "Importa",
            Locale::Pl => "Importuj",
            Locale::Pt => "Importar",
            Locale::Zh => "导入",
            Locale::Ja => "インポート",
        }
    }

    pub fn import_opt_sites(&self) -> &'static str {
        match self.locale {
            Locale::En => "Import remote servers & bookmarks",
            Locale::Cs => "Importovat vzdálené servery a záložky",
            Locale::De => "Entfernte Server & Lesezeichen importieren",
            Locale::Es => "Importar servidores remotos y marcadores",
            Locale::Fr => "Importer les serveurs distants et favoris",
            Locale::It => "Importa server remoti e segnalibri",
            Locale::Pl => "Importuj serwery zdalne i zakładki",
            Locale::Pt => "Importar servidores remotos e favoritos",
            Locale::Zh => "导入远程服务器与书签",
            Locale::Ja => "リモートサーバーとブックマークをインポート",
        }
    }

    pub fn import_opt_passwords(&self) -> &'static str {
        match self.locale {
            Locale::En => "Save decrypted passwords into macOS Keychain",
            Locale::Cs => "Uložit dešifrovaná hesla do macOS Klíčenky",
            Locale::De => "Entschlüsselte Passwörter im macOS-Schlüsselbund speichern",
            Locale::Es => "Guardar contraseñas descifradas en el Llavero de macOS",
            Locale::Fr => "Enregistrer les mots de passe déchiffrés dans le trousseau macOS",
            Locale::It => "Salva password decifrate nel Portachiavi di macOS",
            Locale::Pl => "Zapisz odszyfrowane hasła w Pęku kluczy macOS",
            Locale::Pt => "Salvar senhas descriptografadas nas Chaves do macOS",
            Locale::Zh => "将解密后的密码保存至 macOS 钥匙串",
            Locale::Ja => "復号したパスワードを macOS キーチェーンに保存",
        }
    }

    pub fn import_opt_settings(&self) -> &'static str {
        match self.locale {
            Locale::En => "Restore application settings (appearance, layout)",
            Locale::Cs => "Obnovit nastavení aplikace (vzhled, rozložení)",
            Locale::De => "App-Einstellungen wiederherstellen (Design, Layout)",
            Locale::Es => "Restaurar configuración de la app (apariencia, diseño)",
            Locale::Fr => "Restaurer les paramètres de l'application (apparence)",
            Locale::It => "Ripristina impostazioni dell'app (aspetto, layout)",
            Locale::Pl => "Przywróć ustawienia aplikacji (wygląd, układ)",
            Locale::Pt => "Restaurar configurações do aplicativo (aparência)",
            Locale::Zh => "恢复应用程序设置（外观、布局）",
            Locale::Ja => "アプリ設定を復元 (外観、レイアウト)",
        }
    }

    pub fn import_opt_favorites(&self) -> &'static str {
        match self.locale {
            Locale::En => "Restore favorite directories",
            Locale::Cs => "Obnovit oblíbené složky",
            Locale::De => "Favoriten-Ordner wiederherstellen",
            Locale::Es => "Restaurar carpetas favoritas",
            Locale::Fr => "Restaurer les dossiers favoris",
            Locale::It => "Ripristina cartelle preferite",
            Locale::Pl => "Przywróć ulubione foldery",
            Locale::Pt => "Restaurar pastas favoritas",
            Locale::Zh => "恢复常用文件夹",
            Locale::Ja => "お気に入りフォルダを復元",
        }
    }

    pub fn export_opt_sites(&self) -> &'static str {
        match self.locale {
            Locale::En => "Export remote servers & bookmarks",
            Locale::Cs => "Exportovat vzdálené servery a záložky",
            Locale::De => "Entfernte Server & Lesezeichen exportieren",
            Locale::Es => "Exportar servidores remotos y marcadores",
            Locale::Fr => "Exporter les serveurs distants et favoris",
            Locale::It => "Esporta server remoti e segnalibri",
            Locale::Pl => "Eksportuj serwery zdalne i zakładki",
            Locale::Pt => "Exportar servidores remotos e favoritos",
            Locale::Zh => "导出远程服务器与书签",
            Locale::Ja => "リモートサーバーとブックマークをエクスポート",
        }
    }

    pub fn export_opt_passwords(&self) -> &'static str {
        match self.locale {
            Locale::En => "Include saved passwords (from Keychain)",
            Locale::Cs => "Zahrnout uložená hesla (z Klíčenky)",
            Locale::De => "Gespeicherte Passwörter einbeziehen (aus Schlüsselbund)",
            Locale::Es => "Incluir contraseñas guardadas (del Llavero)",
            Locale::Fr => "Inclure les mots de passe enregistrés (du trousseau)",
            Locale::It => "Includi password salvate (dal Portachiavi)",
            Locale::Pl => "Dołącz zapisane hasła (z Pęku kluczy)",
            Locale::Pt => "Incluir senhas salvas (das Chaves)",
            Locale::Zh => "包含保存的密码（来自钥匙串）",
            Locale::Ja => "保存されたパスワードを含める (キーチェーンから)",
        }
    }

    pub fn export_passwords_warning(&self) -> &'static str {
        match self.locale {
            Locale::En => "Warning: Passwords in the JSON file will be readable for easy migration.",
            Locale::Cs => "Upozornění: Hesla v JSON záloze budou čitelná pro snadný přenos na jiný Mac.",
            Locale::De => "Warnung: Passwörter in der JSON-Datei sind für einfache Migration lesbar.",
            Locale::Es => "Advertencia: Las contraseñas en el archivo JSON serán legibles para facilitar la migración.",
            Locale::Fr => "Attention : les mots de passe du fichier JSON seront lisibles pour faciliter la migration.",
            Locale::It => "Attenzione: le password nel file JSON saranno leggibili per facilitare la migrazione.",
            Locale::Pl => "Ostrzeżenie: Hasła w pliku JSON będą czytelne w celu łatwej migracji.",
            Locale::Pt => "Aviso: As senhas no arquivo JSON poderão ser lidas para facilitar a migração.",
            Locale::Zh => "警告：JSON 文件中的密码为明文形式，便于跨设备迁移。",
            Locale::Ja => "警告: JSON ファイル内のパスワードは移行しやすいよう平文で保存されます。",
        }
    }

    pub fn export_opt_settings(&self) -> &'static str {
        match self.locale {
            Locale::En => "Export application settings (appearance, layout)",
            Locale::Cs => "Exportovat nastavení aplikace (vzhled, rozložení)",
            Locale::De => "App-Einstellungen exportieren (Design, Layout)",
            Locale::Es => "Exportar configuración de la app (apariencia, diseño)",
            Locale::Fr => "Exporter les paramètres de l'application (apparence)",
            Locale::It => "Esporta impostazioni dell'app (aspetto, layout)",
            Locale::Pl => "Eksportuj ustawienia aplikacji (wygląd, układ)",
            Locale::Pt => "Exportar configurações do aplicativo (aparência)",
            Locale::Zh => "导出应用程序设置（外观、布局）",
            Locale::Ja => "アプリ設定をエクスポート (外観、レイアウト)",
        }
    }

    pub fn export_opt_favorites(&self) -> &'static str {
        match self.locale {
            Locale::En => "Export favorite directories",
            Locale::Cs => "Exportovat oblíbené složky",
            Locale::De => "Favoriten-Ordner exportieren",
            Locale::Es => "Exportar carpetas favoritas",
            Locale::Fr => "Exporter les dossiers favoris",
            Locale::It => "Esporta cartelle preferite",
            Locale::Pl => "Eksportuj ulubione foldery",
            Locale::Pt => "Exportar pastas favoritas",
            Locale::Zh => "导出常用文件夹",
            Locale::Ja => "お気に入りフォルダをエクスポート",
        }
    }

    pub fn btn_export_action(&self) -> &'static str {
        match self.locale {
            Locale::En => "Export to File...",
            Locale::Cs => "Exportovat do souboru...",
            Locale::De => "In Datei exportieren...",
            Locale::Es => "Exportar a archivo...",
            Locale::Fr => "Exporter vers un fichier...",
            Locale::It => "Esporta su file...",
            Locale::Pl => "Eksportuj do pliku...",
            Locale::Pt => "Exportar para arquivo...",
            Locale::Zh => "导出到文件...",
            Locale::Ja => "ファイルにエクスポート...",
        }
    }

    pub fn export_description(&self) -> &'static str {
        match self.locale {
            Locale::En => "Select which items you want to include in the backup file.",
            Locale::Cs => "Vyberte, které položky chcete zahrnout do záložního souboru.",
            Locale::De => "Wählen Sie aus, welche Elemente in die Sicherungsdatei aufgenommen werden sollen.",
            Locale::Es => "Seleccione qué elementos desea incluir en el archivo de copia de seguridad.",
            Locale::Fr => "Sélectionnez les éléments à inclure dans le fichier de sauvegarde.",
            Locale::It => "Seleziona quali elementi includere nel file di backup.",
            Locale::Pl => "Wybierz elementy, które chcesz dołączyć do pliku kopii zapasowej.",
            Locale::Pt => "Selecione quais itens deseja incluir no arquivo de backup.",
            Locale::Zh => "选择要包含在备份文件中的项目。",
            Locale::Ja => "バックアップファイルに含める項目を選択してください。",
        }
    }

    pub fn modal_chmod_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Permissions (CHMOD)",
            Locale::Cs => "Oprávnění (CHMOD)",
            Locale::De => "Berechtigungen (CHMOD)",
            Locale::Es => "Permisos (CHMOD)",
            Locale::Fr => "Permissions (CHMOD)",
            Locale::It => "Permessi (CHMOD)",
            Locale::Pl => "Uprawnienia (CHMOD)",
            Locale::Pt => "Permissões (CHMOD)",
            Locale::Zh => "权限 (CHMOD)",
            Locale::Ja => "アクセス権 (CHMOD)",
        }
    }

    pub fn chmod_recursive_label(&self, enabled: bool) -> &'static str {
        match (self.locale, enabled) {
            (Locale::En, true) => "[x] Apply recursively to subdirectories",
            (Locale::En, false) => "[ ] Apply recursively to subdirectories",
            (Locale::Cs, true) => "[x] Aplikovat rekurzivně na podsložky",
            (Locale::Cs, false) => "[ ] Aplikovat rekurzivně na podsložky",
            (Locale::De, true) => "[x] Rekursiv auf Unterordner anwenden",
            (Locale::De, false) => "[ ] Rekursiv auf Unterordner anwenden",
            (Locale::Es, true) => "[x] Aplicar recursivamente a subdirectorios",
            (Locale::Es, false) => "[ ] Aplicar recursivamente a subdirectorios",
            (Locale::Fr, true) => "[x] Appliquer récursivement aux sous-dossiers",
            (Locale::Fr, false) => "[ ] Appliquer récursivement aux sous-dossiers",
            (Locale::It, true) => "[x] Applica ricorsivamente alle sottocartelle",
            (Locale::It, false) => "[ ] Applica ricorsivamente alle sottocartelle",
            (Locale::Pl, true) => "[x] Zastosuj rekurencyjnie do podfolderów",
            (Locale::Pl, false) => "[ ] Zastosuj rekurencyjnie do podfolderów",
            (Locale::Pt, true) => "[x] Aplicar recursivamente a subpastas",
            (Locale::Pt, false) => "[ ] Aplicar recursivamente a subpastas",
            (Locale::Zh, true) => "[x] 递归应用到子目录",
            (Locale::Zh, false) => "[ ] 递归应用到子目录",
            (Locale::Ja, true) => "[x] サブディレクトリにも再帰的に適用",
            (Locale::Ja, false) => "[ ] サブディレクトリにも再帰的に適用",
        }
    }

    pub fn chmod_enabled(&self, on: bool) -> &'static str {
        match (self.locale, on) {
            (Locale::En, true) => "Enabled",
            (Locale::En, false) => "Disabled",
            (Locale::Cs, true) => "Zapnuto",
            (Locale::Cs, false) => "Vypnuto",
            (Locale::De, true) => "Aktiviert",
            (Locale::De, false) => "Deaktiviert",
            (Locale::Es, true) => "Activado",
            (Locale::Es, false) => "Desactivado",
            (Locale::Fr, true) => "Activé",
            (Locale::Fr, false) => "Désactivé",
            (Locale::It, true) => "Attivo",
            (Locale::It, false) => "Disattivo",
            (Locale::Pl, true) => "Włączone",
            (Locale::Pl, false) => "Wyłączone",
            (Locale::Pt, true) => "Ativado",
            (Locale::Pt, false) => "Desativado",
            (Locale::Zh, true) => "已启用",
            (Locale::Zh, false) => "已禁用",
            (Locale::Ja, true) => "有効",
            (Locale::Ja, false) => "無効",
        }
    }

    pub fn modal_sync_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Synchronize Directories",
            Locale::Cs => "Synchronizace adresářů",
            Locale::De => "Verzeichnisse synchronisieren",
            Locale::Es => "Sincronizar directorios",
            Locale::Fr => "Synchroniser répertoires",
            Locale::It => "Sincronizza cartelle",
            Locale::Pl => "Synchronizuj katalogi",
            Locale::Pt => "Sincronizar diretórios",
            Locale::Zh => "同步目录",
            Locale::Ja => "ディレクトリを同期",
        }
    }

    pub fn sync_dir_local_to_remote(&self) -> &'static str {
        match self.locale {
            Locale::En => "Local ➔ Remote (Upload)",
            Locale::Cs => "Lokální ➔ Vzdálený (Nahrát)",
            Locale::De => "Lokal ➔ Server (Hochladen)",
            Locale::Es => "Local ➔ Remoto (Subir)",
            Locale::Fr => "Local ➔ Distant (Téléverser)",
            Locale::It => "Locale ➔ Remoto (Carica)",
            Locale::Pl => "Lokalny ➔ Zdalny (Wyślij)",
            Locale::Pt => "Local ➔ Remoto (Enviar)",
            Locale::Zh => "本地 ➔ 远程 (上传)",
            Locale::Ja => "ローカル ➔ リモート (アップロード)",
        }
    }

    pub fn sync_dir_remote_to_local(&self) -> &'static str {
        match self.locale {
            Locale::En => "Remote ➔ Local (Download)",
            Locale::Cs => "Vzdálený ➔ Lokální (Stáhnout)",
            Locale::De => "Server ➔ Lokal (Herunterladen)",
            Locale::Es => "Remoto ➔ Local (Descargar)",
            Locale::Fr => "Distant ➔ Local (Télécharger)",
            Locale::It => "Remoto ➔ Locale (Scarica)",
            Locale::Pl => "Zdalny ➔ Lokalny (Pobierz)",
            Locale::Pt => "Remoto ➔ Local (Baixar)",
            Locale::Zh => "远程 ➔ 本地 (下载)",
            Locale::Ja => "リモート ➔ ローカル (ダウンロード)",
        }
    }

    pub fn sync_dir_two_way(&self) -> &'static str {
        match self.locale {
            Locale::En => "Both Directions ⇄",
            Locale::Cs => "Obousměrně ⇄",
            Locale::De => "Beide Richtungen ⇄",
            Locale::Es => "Ambas direcciones ⇄",
            Locale::Fr => "Bidirectionnel ⇄",
            Locale::It => "Entrambe le direzioni ⇄",
            Locale::Pl => "Oba kierunki ⇄",
            Locale::Pt => "Ambas as direções ⇄",
            Locale::Zh => "双向同步 ⇄",
            Locale::Ja => "双方向同期 ⇄",
        }
    }

    pub fn sync_opt_recursive(&self) -> &'static str {
        match self.locale {
            Locale::En => "Include subfolders",
            Locale::Cs => "Rekurzivně (podsložky)",
            Locale::De => "Unterordner einbeziehen",
            Locale::Es => "Incluir subcarpetas",
            Locale::Fr => "Inclure sous-dossiers",
            Locale::It => "Includi sottocartelle",
            Locale::Pl => "Uwzględnij podkatalogi",
            Locale::Pt => "Incluir subpastas",
            Locale::Zh => "包含子文件夹",
            Locale::Ja => "サブフォルダを含める",
        }
    }

    pub fn sync_opt_time_size(&self) -> &'static str {
        match self.locale {
            Locale::En => "Modtime & size",
            Locale::Cs => "Čas úpravy a velikost",
            Locale::De => "Zeit & Größe",
            Locale::Es => "Fecha y tamaño",
            Locale::Fr => "Date et taille",
            Locale::It => "Data e dimensione",
            Locale::Pl => "Czas i rozmiar",
            Locale::Pt => "Data e tamanho",
            Locale::Zh => "修改时间和大小",
            Locale::Ja => "更新日時とサイズ",
        }
    }

    pub fn sync_opt_mirror(&self) -> &'static str {
        match self.locale {
            Locale::En => "Mirror (delete missing in target)",
            Locale::Cs => "Zrcadlení (smazat chybějící v cíli)",
            Locale::De => "Spiegeln (fehlende im Ziel löschen)",
            Locale::Es => "Espejo (eliminar faltantes en destino)",
            Locale::Fr => "Miroir (supprimer absents de la cible)",
            Locale::It => "Mirror (elimina mancanti in destinazione)",
            Locale::Pl => "Lustro (usuń brakujące w celu)",
            Locale::Pt => "Espelho (excluir ausentes no destino)",
            Locale::Zh => "镜像 (删除目标中缺失项)",
            Locale::Ja => "ミラー (ターゲットの欠落ファイルを削除)",
        }
    }

    pub fn sync_btn_compare(&self) -> &'static str {
        match self.locale {
            Locale::En => "Compare Directories",
            Locale::Cs => "Porovnat adresáře",
            Locale::De => "Verzeichnisse vergleichen",
            Locale::Es => "Comparar directorios",
            Locale::Fr => "Comparer répertoires",
            Locale::It => "Confronta cartelle",
            Locale::Pl => "Porównaj katalogi",
            Locale::Pt => "Comparar diretórios",
            Locale::Zh => "比较目录",
            Locale::Ja => "ディレクトリを比較",
        }
    }

    pub fn sync_btn_start(&self) -> &'static str {
        match self.locale {
            Locale::En => "Start Synchronization",
            Locale::Cs => "Spustit synchronizaci",
            Locale::De => "Synchronisation starten",
            Locale::Es => "Iniciar sincronización",
            Locale::Fr => "Démarrer synchronisation",
            Locale::It => "Avvia sincronizzazione",
            Locale::Pl => "Rozpocznij synchronizację",
            Locale::Pt => "Iniciar sincronização",
            Locale::Zh => "开始同步",
            Locale::Ja => "同期を開始",
        }
    }

    pub fn sync_status_comparing(&self) -> &'static str {
        match self.locale {
            Locale::En => "Comparing directories...",
            Locale::Cs => "Porovnávám adresáře...",
            Locale::De => "Verzeichnisse werden verglichen...",
            Locale::Es => "Comparando directorios...",
            Locale::Fr => "Comparaison des répertoires...",
            Locale::It => "Confronto in corso...",
            Locale::Pl => "Porównywanie katalogów...",
            Locale::Pt => "Comparando diretórios...",
            Locale::Zh => "正在比较目录...",
            Locale::Ja => "ディレクトリを比較中...",
        }
    }

    pub fn sync_status_identical(&self) -> &'static str {
        match self.locale {
            Locale::En => "Directories are synchronized. No differences found.",
            Locale::Cs => "Adresáře jsou synchronizované. Žádné rozdíly nebyly nalezeny.",
            Locale::De => "Verzeichnisse sind synchronisiert. Keine Unterschiede.",
            Locale::Es => "Directorios sincronizados. No se encontraron diferencias.",
            Locale::Fr => "Répertoires synchronisés. Aucune différence trouvée.",
            Locale::It => "Le cartelle sono sincronizzate. Nessuna differenza.",
            Locale::Pl => "Katalogi są zsynchronizowane. Brak różnic.",
            Locale::Pt => "Diretórios sincronizados. Nenhuma diferença encontrada.",
            Locale::Zh => "目录已同步，未发现任何差异。",
            Locale::Ja => "ディレクトリは同期されています。差分はありません。",
        }
    }

    pub fn sync_col_file(&self) -> &'static str {
        match self.locale {
            Locale::En => "File / Path",
            Locale::Cs => "Soubor / Cesta",
            Locale::De => "Datei / Pfad",
            Locale::Es => "Archivo / Ruta",
            Locale::Fr => "Fichier / Chemin",
            Locale::It => "File / Percorso",
            Locale::Pl => "Plik / Ścieżka",
            Locale::Pt => "Arquivo / Caminho",
            Locale::Zh => "文件 / 路径",
            Locale::Ja => "ファイル / パス",
        }
    }

    pub fn sync_col_action(&self) -> &'static str {
        match self.locale {
            Locale::En => "Action",
            Locale::Cs => "Akce",
            Locale::De => "Aktion",
            Locale::Es => "Acción",
            Locale::Fr => "Action",
            Locale::It => "Azione",
            Locale::Pl => "Akcja",
            Locale::Pt => "Ação",
            Locale::Zh => "操作",
            Locale::Ja => "アクション",
        }
    }

    pub fn sync_col_source(&self) -> &'static str {
        match self.locale {
            Locale::En => "Local",
            Locale::Cs => "Lokální",
            Locale::De => "Lokal",
            Locale::Es => "Local",
            Locale::Fr => "Local",
            Locale::It => "Locale",
            Locale::Pl => "Lokalny",
            Locale::Pt => "Local",
            Locale::Zh => "本地",
            Locale::Ja => "ローカル",
        }
    }

    pub fn sync_col_target(&self) -> &'static str {
        match self.locale {
            Locale::En => "Remote",
            Locale::Cs => "Vzdálený",
            Locale::De => "Server",
            Locale::Es => "Remoto",
            Locale::Fr => "Distant",
            Locale::It => "Remoto",
            Locale::Pl => "Zdalny",
            Locale::Pt => "Remoto",
            Locale::Zh => "远程",
            Locale::Ja => "リモート",
        }
    }

    pub fn sync_col_reason(&self) -> &'static str {
        match self.locale {
            Locale::En => "Reason",
            Locale::Cs => "Důvod",
            Locale::De => "Grund",
            Locale::Es => "Motivo",
            Locale::Fr => "Raison",
            Locale::It => "Motivo",
            Locale::Pl => "Powód",
            Locale::Pt => "Motivo",
            Locale::Zh => "原因",
            Locale::Ja => "理由",
        }
    }

    pub fn sync_select_all(&self) -> &'static str {
        match self.locale {
            Locale::En => "Select All",
            Locale::Cs => "Vybrat vše",
            Locale::De => "Alle auswählen",
            Locale::Es => "Seleccionar todo",
            Locale::Fr => "Tout sélectionner",
            Locale::It => "Seleziona tutto",
            Locale::Pl => "Zaznacz wszystko",
            Locale::Pt => "Selecionar tudo",
            Locale::Zh => "全选",
            Locale::Ja => "すべて選択",
        }
    }

    pub fn sync_deselect_all(&self) -> &'static str {
        match self.locale {
            Locale::En => "Deselect All",
            Locale::Cs => "Odznačit vše",
            Locale::De => "Alle abwählen",
            Locale::Es => "Deseleccionar todo",
            Locale::Fr => "Tout désélectionner",
            Locale::It => "Deseleziona tutto",
            Locale::Pl => "Odznacz wszystko",
            Locale::Pt => "Desmarcar tudo",
            Locale::Zh => "取消全选",
            Locale::Ja => "選択解除",
        }
    }

    pub fn modal_new_folder_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "New Folder",
            Locale::Cs => "Nová složka",
            Locale::De => "Neuer Ordner",
            Locale::Es => "Nueva carpeta",
            Locale::Fr => "Nouveau dossier",
            Locale::It => "Nuova cartella",
            Locale::Pl => "Nowy folder",
            Locale::Pt => "Nova pasta",
            Locale::Zh => "新建文件夹",
            Locale::Ja => "新規フォルダ",
        }
    }

    pub fn modal_rename_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Rename",
            Locale::Cs => "Přejmenovat",
            Locale::De => "Umbenennen",
            Locale::Es => "Renombrar",
            Locale::Fr => "Renommer",
            Locale::It => "Rinomina",
            Locale::Pl => "Zmień nazwę",
            Locale::Pt => "Renomear",
            Locale::Zh => "重命名",
            Locale::Ja => "名前を変更",
        }
    }

    pub fn modal_delete_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Delete Item",
            Locale::Cs => "Smazat položku",
            Locale::De => "Element löschen",
            Locale::Es => "Eliminar elemento",
            Locale::Fr => "Supprimer l'élément",
            Locale::It => "Elimina elemento",
            Locale::Pl => "Usuń element",
            Locale::Pt => "Excluir item",
            Locale::Zh => "删除项目",
            Locale::Ja => "項目を削除",
        }
    }

    pub fn modal_go_to_folder_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Go to Folder",
            Locale::Cs => "Přejít do složky",
            Locale::De => "Gehe zu Ordner",
            Locale::Es => "Ir a la carpeta",
            Locale::Fr => "Aller au dossier",
            Locale::It => "Vai alla cartella",
            Locale::Pl => "Przejdź do folderu",
            Locale::Pt => "Ir para a pasta",
            Locale::Zh => "前往文件夹",
            Locale::Ja => "フォルダへ移動",
        }
    }

    pub fn btn_go(&self) -> &'static str {
        match self.locale {
            Locale::En => "Go",
            Locale::Cs => "Přejít",
            Locale::De => "Öffnen",
            Locale::Es => "Ir",
            Locale::Fr => "Aller",
            Locale::It => "Vai",
            Locale::Pl => "Idź",
            Locale::Pt => "Ir",
            Locale::Zh => "前往",
            Locale::Ja => "移動",
        }
    }

    pub fn modal_compress_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Compress to Archive",
            Locale::Cs => "Zabalit do archivu",
            Locale::De => "In Archiv komprimieren",
            Locale::Es => "Comprimir a archivo",
            Locale::Fr => "Compresser dans l'archive",
            Locale::It => "Comprimi in archivio",
            Locale::Pl => "Spakuj do archiwum",
            Locale::Pt => "Comprimir para arquivo",
            Locale::Zh => "压缩到归档",
            Locale::Ja => "アーカイブに圧縮",
        }
    }

    pub fn modal_extract_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Extract Archive",
            Locale::Cs => "Rozbalit archiv",
            Locale::De => "Archiv entpacken",
            Locale::Es => "Extraer archivo",
            Locale::Fr => "Extraire l'archive",
            Locale::It => "Estrai archivio",
            Locale::Pl => "Wypakuj archiwum",
            Locale::Pt => "Extrair arquivo",
            Locale::Zh => "解压归档",
            Locale::Ja => "アーカイブを展開",
        }
    }

    pub fn btn_compress(&self) -> &'static str {
        match self.locale {
            Locale::En => "Compress",
            Locale::Cs => "Zabalit",
            Locale::De => "Komprimieren",
            Locale::Es => "Comprimir",
            Locale::Fr => "Compresser",
            Locale::It => "Comprimi",
            Locale::Pl => "Spakuj",
            Locale::Pt => "Comprimir",
            Locale::Zh => "压缩",
            Locale::Ja => "圧縮",
        }
    }

    pub fn btn_extract(&self) -> &'static str {
        match self.locale {
            Locale::En => "Extract",
            Locale::Cs => "Rozbalit",
            Locale::De => "Entpacken",
            Locale::Es => "Extraer",
            Locale::Fr => "Extraire",
            Locale::It => "Estrai",
            Locale::Pl => "Wypakuj",
            Locale::Pt => "Extrair",
            Locale::Zh => "解压",
            Locale::Ja => "展開",
        }
    }

    pub fn lbl_archive_format(&self) -> &'static str {
        match self.locale {
            Locale::En => "Format",
            Locale::Cs => "Formát",
            Locale::De => "Format",
            Locale::Es => "Formato",
            Locale::Fr => "Format",
            Locale::It => "Formato",
            Locale::Pl => "Format",
            Locale::Pt => "Formato",
            Locale::Zh => "格式",
            Locale::Ja => "フォーマット",
        }
    }

    pub fn menu_go_to_folder(&self) -> &'static str {
        self.modal_go_to_folder_title()
    }

    pub fn btn_disconnect(&self) -> &'static str {
        match self.locale {
            Locale::En => "Disconnect",
            Locale::Cs => "Odpojit",
            Locale::De => "Trennen",
            Locale::Es => "Desconectar",
            Locale::Fr => "Déconnecter",
            Locale::It => "Disconnetti",
            Locale::Pl => "Rozłącz",
            Locale::Pt => "Desconectar",
            Locale::Zh => "断开连接",
            Locale::Ja => "切断",
        }
    }

    pub fn btn_connect_server(&self) -> &'static str {
        match self.locale {
            Locale::En => "Connect to Server...",
            Locale::Cs => "Připojit k serveru...",
            Locale::De => "Mit Server verbinden...",
            Locale::Es => "Conectar al servidor...",
            Locale::Fr => "Se connecter au serveur...",
            Locale::It => "Connetti al server...",
            Locale::Pl => "Połącz z serwerem...",
            Locale::Pt => "Conectar ao servidor...",
            Locale::Zh => "连接到服务器...",
            Locale::Ja => "サーバーに接続...",
        }
    }

    pub fn menu_check_for_updates(&self) -> &'static str {
        match self.locale {
            Locale::En => "Check for Updates...",
            Locale::Cs => "Zkontrolovat aktualizace...",
            Locale::De => "Nach Updates suchen...",
            Locale::Es => "Buscar actualizaciones...",
            Locale::Fr => "Rechercher des mises à jour...",
            Locale::It => "Verifica aggiornamenti...",
            Locale::Pl => "Sprawdź dostępność aktualizacji...",
            Locale::Pt => "Verificar atualizações...",
            Locale::Zh => "检查更新...",
            Locale::Ja => "アップデートを確認...",
        }
    }

    pub fn update_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Software Update",
            Locale::Cs => "Aktualizace aplikace",
            Locale::De => "Software-Update",
            Locale::Es => "Actualización de software",
            Locale::Fr => "Mise à jour du logiciel",
            Locale::It => "Aggiornamento software",
            Locale::Pl => "Aktualizacja oprogramowania",
            Locale::Pt => "Atualização de software",
            Locale::Zh => "软件更新",
            Locale::Ja => "ソフトウェア・アップデート",
        }
    }

    pub fn update_available_msg(&self) -> &'static str {
        match self.locale {
            Locale::En => "A new version of Ruster is available!",
            Locale::Cs => "Je k dispozici nová verze Ruster!",
            Locale::De => "Eine neue Version von Ruster ist verfügbar!",
            Locale::Es => "¡Hay una nueva versión de Ruster disponible!",
            Locale::Fr => "Une nouvelle version de Ruster est disponible !",
            Locale::It => "È disponibile una nuova versione di Ruster!",
            Locale::Pl => "Dostępna jest nowa wersja Ruster!",
            Locale::Pt => "Uma nova versão do Ruster está disponível!",
            Locale::Zh => "Ruster 有新版本可用！",
            Locale::Ja => "Ruster の新しいバージョンが利用可能です！",
        }
    }

    pub fn update_uptodate_msg(&self) -> &'static str {
        match self.locale {
            Locale::En => "Ruster is up to date.",
            Locale::Cs => "Máte nejnovější verzi Ruster.",
            Locale::De => "Ruster ist auf dem neuesten Stand.",
            Locale::Es => "Ruster está actualizado.",
            Locale::Fr => "Ruster est à jour.",
            Locale::It => "Ruster è aggiornato.",
            Locale::Pl => "Ruster jest aktualny.",
            Locale::Pt => "O Ruster está atualizado.",
            Locale::Zh => "Ruster 已是最新版本。",
            Locale::Ja => "Ruster は最新の状態です。",
        }
    }

    pub fn update_brew_hint(&self) -> &'static str {
        match self.locale {
            Locale::En => "If you installed via Homebrew, run in Terminal:",
            Locale::Cs => "Pokud máte aplikaci z Homebrew, spusťte v Terminálu:",
            Locale::De => "Falls über Homebrew installiert, im Terminal ausführen:",
            Locale::Es => "Si instaló a través de Homebrew, ejecute en la Terminal:",
            Locale::Fr => "Si installé via Homebrew, exécutez dans le Terminal :",
            Locale::It => "Se installato tramite Homebrew, esegui nel Terminale:",
            Locale::Pl => "Jeśli zainstalowano przez Homebrew, uruchom w Terminalu:",
            Locale::Pt => "Se instalado via Homebrew, execute no Terminal:",
            Locale::Zh => "如果是通过 Homebrew 安装的，请在终端中运行：",
            Locale::Ja => "Homebrew でインストールした場合は、ターミナルで実行してください：",
        }
    }

    pub fn update_download_btn(&self) -> &'static str {
        match self.locale {
            Locale::En => "Download Release",
            Locale::Cs => "Stáhnout z GitHubu",
            Locale::De => "Release herunterladen",
            Locale::Es => "Descargar versión",
            Locale::Fr => "Télécharger la version",
            Locale::It => "Scarica versione",
            Locale::Pl => "Pobierz wydanie",
            Locale::Pt => "Baixar versão",
            Locale::Zh => "下载新版本",
            Locale::Ja => "リリースをダウンロード",
        }
    }

    pub fn update_btn_now(&self) -> &'static str {
        match self.locale {
            Locale::En => "Update Now",
            Locale::Cs => "Aktualizovat nyní",
            Locale::De => "Jetzt aktualisieren",
            Locale::Es => "Actualizar ahora",
            Locale::Fr => "Mettre à jour maintenant",
            Locale::It => "Aggiorna ora",
            Locale::Pl => "Zaktualizuj teraz",
            Locale::Pt => "Atualizar agora",
            Locale::Zh => "立即更新",
            Locale::Ja => "今すぐ更新",
        }
    }

    pub fn update_updating_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Updating Ruster...",
            Locale::Cs => "Aktualizuji Ruster...",
            Locale::De => "Ruster wird aktualisiert...",
            Locale::Es => "Actualizando Ruster...",
            Locale::Fr => "Mise à jour de Ruster...",
            Locale::It => "Aggiornamento di Ruster...",
            Locale::Pl => "Aktualizowanie Ruster...",
            Locale::Pt => "Atualizando Ruster...",
            Locale::Zh => "正在更新 Ruster...",
            Locale::Ja => "Ruster を更新中...",
        }
    }

    pub fn update_success_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Update Installed Successfully!",
            Locale::Cs => "Aktualizace úspěšně nainstalována!",
            Locale::De => "Update erfolgreich installiert!",
            Locale::Es => "¡Actualización instalada con éxito!",
            Locale::Fr => "Mise à jour installée avec succès !",
            Locale::It => "Aggiornamento installato con successo!",
            Locale::Pl => "Aktualizacja zainstalowana pomyślnie!",
            Locale::Pt => "Atualização instalada com sucesso!",
            Locale::Zh => "更新已成功安装！",
            Locale::Ja => "更新が正常にインストールされました！",
        }
    }

    pub fn update_restart_btn(&self) -> &'static str {
        match self.locale {
            Locale::En => "Restart Ruster",
            Locale::Cs => "Restartovat Ruster",
            Locale::De => "Ruster neu starten",
            Locale::Es => "Reiniciar Ruster",
            Locale::Fr => "Redémarrer Ruster",
            Locale::It => "Riavvia Ruster",
            Locale::Pl => "Uruchom ponownie Ruster",
            Locale::Pt => "Reiniciar Ruster",
            Locale::Zh => "重启 Ruster",
            Locale::Ja => "Ruster を再起動",
        }
    }

    pub fn update_restart_desc(&self) -> &'static str {
        match self.locale {
            Locale::En => "The new version is installed. Restart to apply the update.",
            Locale::Cs => "Nová verze je připravena. Restartujte aplikaci pro dokončení.",
            Locale::De => "Die neue Version ist installiert. Starten Sie neu, um das Update anzuwenden.",
            Locale::Es => "La nueva versión está instalada. Reinicie para aplicar la actualización.",
            Locale::Fr => "La nouvelle version est installée. Redémarrez pour appliquer la mise à jour.",
            Locale::It => "La nuova versione è installata. Riavvia per applicare l'aggiornamento.",
            Locale::Pl => "Nowa wersja jest zainstalowana. Uruchom ponownie, aby zastosować aktualizację.",
            Locale::Pt => "A nova versão está instalada. Reinicie para aplicar a atualização.",
            Locale::Zh => "新版本已安装。重启以应用更新。",
            Locale::Ja => "新しいバージョンがインストールされました。再起動して適用してください。",
        }
    }

    pub fn update_later_btn(&self) -> &'static str {
        match self.locale {
            Locale::En => "Later",
            Locale::Cs => "Později",
            Locale::De => "Später",
            Locale::Es => "Más tarde",
            Locale::Fr => "Plus tard",
            Locale::It => "Più tardi",
            Locale::Pl => "Później",
            Locale::Pt => "Mais tarde",
            Locale::Zh => "稍后",
            Locale::Ja => "後で",
        }
    }

    pub fn update_copy_cmd(&self) -> &'static str {
        match self.locale {
            Locale::En => "Copy",
            Locale::Cs => "Kopírovat",
            Locale::De => "Kopieren",
            Locale::Es => "Copiar",
            Locale::Fr => "Copier",
            Locale::It => "Copia",
            Locale::Pl => "Kopiuj",
            Locale::Pt => "Copiar",
            Locale::Zh => "复制",
            Locale::Ja => "コピー",
        }
    }

    pub fn update_copied(&self) -> &'static str {
        match self.locale {
            Locale::En => "Copied!",
            Locale::Cs => "Zkopírováno!",
            Locale::De => "Kopiert!",
            Locale::Es => "¡Copiado!",
            Locale::Fr => "Copié !",
            Locale::It => "Copiato!",
            Locale::Pl => "Skopiowano!",
            Locale::Pt => "Copiado!",
            Locale::Zh => "已复制！",
            Locale::Ja => "コピーしました！",
        }
    }

    pub fn update_checking_msg(&self) -> &'static str {
        match self.locale {
            Locale::En => "Checking for updates...",
            Locale::Cs => "Kontroluji dostupnost aktualizací...",
            Locale::De => "Suche nach Updates...",
            Locale::Es => "Comprobando actualizaciones...",
            Locale::Fr => "Recherche de mises à jour...",
            Locale::It => "Verifica degli aggiornamenti...",
            Locale::Pl => "Sprawdzanie aktualizacji...",
            Locale::Pt => "Verificando atualizações...",
            Locale::Zh => "正在检查更新...",
            Locale::Ja => "アップデートを確認中...",
        }
    }

    pub fn favorites_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Favorite Locations",
            Locale::Cs => "Oblíbené lokace",
            Locale::De => "Favoriten",
            Locale::Es => "Ubicaciones favoritas",
            Locale::Fr => "Emplacements favoris",
            Locale::It => "Posizioni preferite",
            Locale::Pl => "Ulubione lokalizacje",
            Locale::Pt => "Locais favoritos",
            Locale::Zh => "常用位置",
            Locale::Ja => "よく使う場所",
        }
    }

    pub fn favorites_add_current(&self) -> &'static str {
        match self.locale {
            Locale::En => "Add current location",
            Locale::Cs => "Přidat toto umístění do oblíbených",
            Locale::De => "Aktuellen Ort zu Favoriten hinzufügen",
            Locale::Es => "Añadir ubicación actual a favoritos",
            Locale::Fr => "Ajouter l'emplacement actuel aux favoris",
            Locale::It => "Aggiungi posizione corrente ai preferiti",
            Locale::Pl => "Dodaj bieżącą lokalizację do ulubionych",
            Locale::Pt => "Adicionar local atual aos favoritos",
            Locale::Zh => "添加当前位置到常用位置",
            Locale::Ja => "現在の場所をお気に入りに追加",
        }
    }

    pub fn favorites_already_added(&self) -> &'static str {
        match self.locale {
            Locale::En => "Location is in favorites",
            Locale::Cs => "Umístění je v oblíbených",
            Locale::De => "Ort ist in den Favoriten",
            Locale::Es => "La ubicación está en favoritos",
            Locale::Fr => "L'emplacement est dans les favoris",
            Locale::It => "La posizione è nei preferiti",
            Locale::Pl => "Lokalizacja jest w ulubionych",
            Locale::Pt => "O local está nos favoritos",
            Locale::Zh => "当前位置已在常用位置中",
            Locale::Ja => "現在の場所はお気に入りに登録済みです",
        }
    }

    pub fn favorites_empty(&self) -> &'static str {
        match self.locale {
            Locale::En => "No favorite locations yet",
            Locale::Cs => "Žádné oblíbené lokace",
            Locale::De => "Noch keine Favoriten",
            Locale::Es => "Sin ubicaciones favoritas aún",
            Locale::Fr => "Aucun emplacement favori",
            Locale::It => "Nessuna posizione preferita",
            Locale::Pl => "Brak ulubionych lokalizacji",
            Locale::Pt => "Nenhum local favorito ainda",
            Locale::Zh => "暂无常用位置",
            Locale::Ja => "お気に入りはまだありません",
        }
    }

    pub fn modal_multirename_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Multi-Rename Tool",
            Locale::Cs => "Hromadné přejmenování",
            Locale::De => "Mehrfach-Umbenennung",
            Locale::Es => "Herramienta de cambio múltiple de nombre",
            Locale::Fr => "Outil de renommage par lot",
            Locale::It => "Strumento di ridenominazione multipla",
            Locale::Pl => "Narzędzie wielokrotnej zmiany nazwy",
            Locale::Pt => "Ferramenta de renomeação em lote",
            Locale::Zh => "批量重命名工具",
            Locale::Ja => "一括リネームツール",
        }
    }

    pub fn lbl_find(&self) -> &'static str {
        match self.locale {
            Locale::En => "Find:",
            Locale::Cs => "Najít:",
            Locale::De => "Suchen:",
            Locale::Es => "Buscar:",
            Locale::Fr => "Rechercher :",
            Locale::It => "Trova:",
            Locale::Pl => "Znajdź:",
            Locale::Pt => "Localizar:",
            Locale::Zh => "查找：",
            Locale::Ja => "検索：",
        }
    }

    pub fn lbl_replace(&self) -> &'static str {
        match self.locale {
            Locale::En => "Replace with:",
            Locale::Cs => "Nahradit za:",
            Locale::De => "Ersetzen durch:",
            Locale::Es => "Reemplazar con:",
            Locale::Fr => "Remplacer par :",
            Locale::It => "Sostituisci con:",
            Locale::Pl => "Zamień na:",
            Locale::Pt => "Substituir por:",
            Locale::Zh => "替换为：",
            Locale::Ja => "置換：",
        }
    }

    pub fn lbl_regex(&self) -> &'static str {
        "RegEx"
    }

    pub fn lbl_case_sensitive(&self) -> &'static str {
        match self.locale {
            Locale::En => "Case sensitive",
            Locale::Cs => "Rozlišovat velikost písmen",
            Locale::De => "Groß-/Kleinschreibung beachten",
            Locale::Es => "Distinguir mayúsculas/minúsculas",
            Locale::Fr => "Respecter la casse",
            Locale::It => "Distingui maiuscole/minuscole",
            Locale::Pl => "Rozróżniaj wielkość liter",
            Locale::Pt => "Diferenciar maiúsculas/minúsculas",
            Locale::Zh => "区分大小写",
            Locale::Ja => "大文字と小文字を区別",
        }
    }

    pub fn lbl_counter(&self) -> &'static str {
        match self.locale {
            Locale::En => "Counter:",
            Locale::Cs => "Počítadlo:",
            Locale::De => "Zähler:",
            Locale::Es => "Contador:",
            Locale::Fr => "Compteur :",
            Locale::It => "Contatore:",
            Locale::Pl => "Licznik:",
            Locale::Pt => "Contador:",
            Locale::Zh => "计数器：",
            Locale::Ja => "カウンター：",
        }
    }

    pub fn lbl_start(&self) -> &'static str {
        match self.locale {
            Locale::En => "Start:",
            Locale::Cs => "Od:",
            Locale::De => "Start:",
            Locale::Es => "Inicio:",
            Locale::Fr => "Début :",
            Locale::It => "Inizio:",
            Locale::Pl => "Początek:",
            Locale::Pt => "Início:",
            Locale::Zh => "起始：",
            Locale::Ja => "開始：",
        }
    }

    pub fn lbl_step(&self) -> &'static str {
        match self.locale {
            Locale::En => "Step:",
            Locale::Cs => "Krok:",
            Locale::De => "Schritt:",
            Locale::Es => "Paso:",
            Locale::Fr => "Pas :",
            Locale::It => "Passo:",
            Locale::Pl => "Krok:",
            Locale::Pt => "Passo:",
            Locale::Zh => "步长：",
            Locale::Ja => "ステップ：",
        }
    }

    pub fn lbl_digits(&self) -> &'static str {
        match self.locale {
            Locale::En => "Digits:",
            Locale::Cs => "Číslice:",
            Locale::De => "Stellen:",
            Locale::Es => "Dígitos:",
            Locale::Fr => "Chiffres :",
            Locale::It => "Cifre:",
            Locale::Pl => "Cyfry:",
            Locale::Pt => "Dígitos:",
            Locale::Zh => "位数：",
            Locale::Ja => "桁数：",
        }
    }

    pub fn lbl_case_transform(&self) -> &'static str {
        match self.locale {
            Locale::En => "Case:",
            Locale::Cs => "Změna písmen:",
            Locale::De => "Groß-/Kleinschreibung:",
            Locale::Es => "Mayúsculas/minúsculas:",
            Locale::Fr => "Casse :",
            Locale::It => "Maiuscole/minuscole:",
            Locale::Pl => "Wielkość liter:",
            Locale::Pt => "Maiúsculas/minúsculas:",
            Locale::Zh => "大小写：",
            Locale::Ja => "大文字/小文字：",
        }
    }

    pub fn lbl_ext_transform(&self) -> &'static str {
        match self.locale {
            Locale::En => "Extension:",
            Locale::Cs => "Přípona:",
            Locale::De => "Erweiterung:",
            Locale::Es => "Extensión:",
            Locale::Fr => "Extension :",
            Locale::It => "Estensione:",
            Locale::Pl => "Rozszerzenie:",
            Locale::Pt => "Extensão:",
            Locale::Zh => "扩展名：",
            Locale::Ja => "拡張子：",
        }
    }

    pub fn col_old_name(&self) -> &'static str {
        match self.locale {
            Locale::En => "Original Name",
            Locale::Cs => "Původní název",
            Locale::De => "Ursprünglicher Name",
            Locale::Es => "Nombre original",
            Locale::Fr => "Nom d'origine",
            Locale::It => "Nome originale",
            Locale::Pl => "Pierwotna nazwa",
            Locale::Pt => "Nome original",
            Locale::Zh => "原名称",
            Locale::Ja => "元の名前",
        }
    }

    pub fn col_new_name(&self) -> &'static str {
        match self.locale {
            Locale::En => "New Name",
            Locale::Cs => "Nový název",
            Locale::De => "Neuer Name",
            Locale::Es => "Nuevo nombre",
            Locale::Fr => "Nouveau nom",
            Locale::It => "Nuovo nome",
            Locale::Pl => "Nowa nazwa",
            Locale::Pt => "Novo nome",
            Locale::Zh => "新名称",
            Locale::Ja => "新しい名前",
        }
    }

    pub fn btn_rename(&self) -> &'static str {
        match self.locale {
            Locale::En => "Rename",
            Locale::Cs => "Přejmenovat",
            Locale::De => "Umbenennen",
            Locale::Es => "Renombrar",
            Locale::Fr => "Renommer",
            Locale::It => "Rinomina",
            Locale::Pl => "Zmień nazwę",
            Locale::Pt => "Renomear",
            Locale::Zh => "重命名",
            Locale::Ja => "リネーム",
        }
    }

    pub fn menu_multirename(&self) -> &'static str {
        match self.locale {
            Locale::En => "Multi-Rename Tool...",
            Locale::Cs => "Hromadné přejmenování...",
            Locale::De => "Mehrfach-Umbenennung...",
            Locale::Es => "Cambio múltiple de nombre...",
            Locale::Fr => "Renommage par lot...",
            Locale::It => "Ridenominazione multipla...",
            Locale::Pl => "Wielokrotna zmiana nazwy...",
            Locale::Pt => "Renomeação em lote...",
            Locale::Zh => "批量重命名...",
            Locale::Ja => "一括リネーム...",
        }
    }

    pub fn modal_find_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Find Files",
            Locale::Cs => "Najít soubory",
            Locale::De => "Dateien suchen",
            Locale::Es => "Buscar archivos",
            Locale::Fr => "Rechercher des fichiers",
            Locale::It => "Cerca file",
            Locale::Pl => "Szukaj plików",
            Locale::Pt => "Localizar ficheiros",
            Locale::Zh => "查找文件",
            Locale::Ja => "ファイルを検索",
        }
    }

    pub fn lbl_search_in(&self) -> &'static str {
        match self.locale {
            Locale::En => "Search in:",
            Locale::Cs => "Hledat v:",
            Locale::De => "Suchen in:",
            Locale::Es => "Buscar en:",
            Locale::Fr => "Rechercher dans :",
            Locale::It => "Cerca in:",
            Locale::Pl => "Szukaj w:",
            Locale::Pt => "Procurar em:",
            Locale::Zh => "搜索位置：",
            Locale::Ja => "検索場所：",
        }
    }

    pub fn lbl_file_mask(&self) -> &'static str {
        match self.locale {
            Locale::En => "File mask:",
            Locale::Cs => "Maska souboru:",
            Locale::De => "Dateimaske:",
            Locale::Es => "Máscara de archivo:",
            Locale::Fr => "Masque de fichier :",
            Locale::It => "Maschera file:",
            Locale::Pl => "Maska pliku:",
            Locale::Pt => "Máscara de ficheiro:",
            Locale::Zh => "文件掩码：",
            Locale::Ja => "ファイルマスク：",
        }
    }

    pub fn lbl_containing_text(&self) -> &'static str {
        match self.locale {
            Locale::En => "Containing text:",
            Locale::Cs => "Obsahuje text:",
            Locale::De => "Enthaltener Text:",
            Locale::Es => "Contiene texto:",
            Locale::Fr => "Contenant le texte :",
            Locale::It => "Contiene il testo:",
            Locale::Pl => "Zawiera tekst:",
            Locale::Pt => "Contendo o texto:",
            Locale::Zh => "包含文本：",
            Locale::Ja => "含まれるテキスト：",
        }
    }

    pub fn lbl_recursive(&self) -> &'static str {
        match self.locale {
            Locale::En => "Search subfolders",
            Locale::Cs => "Prohledávat podsložky",
            Locale::De => "Unterordner durchsuchen",
            Locale::Es => "Buscar en subcarpetas",
            Locale::Fr => "Rechercher dans les sous-dossiers",
            Locale::It => "Cerca nelle sottocartelle",
            Locale::Pl => "Przeszukuj podkatalogi",
            Locale::Pt => "Procurar em subpastas",
            Locale::Zh => "搜索子文件夹",
            Locale::Ja => "サブフォルダも検索",
        }
    }

    pub fn lbl_min_size(&self) -> &'static str {
        match self.locale {
            Locale::En => "Min size (KB):",
            Locale::Cs => "Min. velikost (KB):",
            Locale::De => "Mindestgröße (KB):",
            Locale::Es => "Tamaño mín. (KB):",
            Locale::Fr => "Taille min. (Ko) :",
            Locale::It => "Dimensione min (KB):",
            Locale::Pl => "Min. rozmiar (KB):",
            Locale::Pt => "Tamanho mín. (KB):",
            Locale::Zh => "最小大小 (KB)：",
            Locale::Ja => "最小サイズ (KB)：",
        }
    }

    pub fn lbl_max_size(&self) -> &'static str {
        match self.locale {
            Locale::En => "Max size (KB):",
            Locale::Cs => "Max. velikost (KB):",
            Locale::De => "Maximalgröße (KB):",
            Locale::Es => "Tamaño máx. (KB):",
            Locale::Fr => "Taille max. (Ko) :",
            Locale::It => "Dimensione max (KB):",
            Locale::Pl => "Maks. rozmiar (KB):",
            Locale::Pt => "Tamanho máx. (KB):",
            Locale::Zh => "最大大小 (KB)：",
            Locale::Ja => "最大サイズ (KB)：",
        }
    }

    pub fn lbl_modified_days(&self) -> &'static str {
        match self.locale {
            Locale::En => "Modified within (days):",
            Locale::Cs => "Změněno za (dny):",
            Locale::De => "Geändert in den letzten (Tagen):",
            Locale::Es => "Modificado en (días):",
            Locale::Fr => "Modifié depuis (jours) :",
            Locale::It => "Modificato negli ultimi (giorni):",
            Locale::Pl => "Zmodyfikowano w ciągu (dni):",
            Locale::Pt => "Modificado nos últimos (dias):",
            Locale::Zh => "最近修改天数：",
            Locale::Ja => "変更された日数以内：",
        }
    }

    pub fn btn_search(&self) -> &'static str {
        match self.locale {
            Locale::En => "Start Search",
            Locale::Cs => "Spustit hledání",
            Locale::De => "Suche starten",
            Locale::Es => "Iniciar búsqueda",
            Locale::Fr => "Démarrer la recherche",
            Locale::It => "Avvia ricerca",
            Locale::Pl => "Rozpocznij szukanie",
            Locale::Pt => "Iniciar pesquisa",
            Locale::Zh => "开始搜索",
            Locale::Ja => "検索開始",
        }
    }

    pub fn btn_stop(&self) -> &'static str {
        match self.locale {
            Locale::En => "Stop",
            Locale::Cs => "Zastavit",
            Locale::De => "Stoppen",
            Locale::Es => "Detener",
            Locale::Fr => "Arrêter",
            Locale::It => "Interrompi",
            Locale::Pl => "Zatrzymaj",
            Locale::Pt => "Parar",
            Locale::Zh => "停止",
            Locale::Ja => "停止",
        }
    }

    pub fn btn_feed_to_listbox(&self) -> &'static str {
        match self.locale {
            Locale::En => "Feed to Panel",
            Locale::Cs => "Přenést do panelu",
            Locale::De => "In Panel übertragen",
            Locale::Es => "Enviar al panel",
            Locale::Fr => "Transférer dans le panneau",
            Locale::It => "Invia al pannello",
            Locale::Pl => "Przekaż do panelu",
            Locale::Pt => "Transferir para o painel",
            Locale::Zh => "发送到面板",
            Locale::Ja => "パネルに反映",
        }
    }

    pub fn lbl_results_count(&self) -> &'static str {
        match self.locale {
            Locale::En => "Found items:",
            Locale::Cs => "Nalezeno položek:",
            Locale::De => "Gefundene Elemente:",
            Locale::Es => "Elementos encontrados:",
            Locale::Fr => "Éléments trouvés :",
            Locale::It => "Elementi trovati:",
            Locale::Pl => "Znalezione elementy:",
            Locale::Pt => "Itens encontrados:",
            Locale::Zh => "找到的项目：",
            Locale::Ja => "見つかった項目：",
        }
    }

    pub fn menu_find_files(&self) -> &'static str {
        match self.locale {
            Locale::En => "Find Files...",
            Locale::Cs => "Najít soubory...",
            Locale::De => "Dateien suchen...",
            Locale::Es => "Buscar archivos...",
            Locale::Fr => "Rechercher des fichiers...",
            Locale::It => "Cerca file...",
            Locale::Pl => "Szukaj plików...",
            Locale::Pt => "Localizar ficheiros...",
            Locale::Zh => "查找文件...",
            Locale::Ja => "ファイルを検索...",
        }
    }

    pub fn modal_compare_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Compare Files by Content",
            Locale::Cs => "Porovnání souborů podle obsahu",
            Locale::De => "Dateien nach Inhalt vergleichen",
            Locale::Es => "Comparar archivos por contenido",
            Locale::Fr => "Comparer les fichiers par contenu",
            Locale::It => "Confronta file per contenuto",
            Locale::Pl => "Porównaj pliki według zawartości",
            Locale::Pt => "Comparar ficheiros por conteúdo",
            Locale::Zh => "按内容比较文件",
            Locale::Ja => "ファイルの内容を比較",
        }
    }

    pub fn lbl_identical(&self) -> &'static str {
        match self.locale {
            Locale::En => "The files are identical",
            Locale::Cs => "Soubory jsou identické",
            Locale::De => "Die Dateien sind identisch",
            Locale::Es => "Los archivos son idénticos",
            Locale::Fr => "Les fichiers sont identiques",
            Locale::It => "I file sono identici",
            Locale::Pl => "Pliki są identyczne",
            Locale::Pt => "Os ficheiros são idênticos",
            Locale::Zh => "文件完全相同",
            Locale::Ja => "ファイルは同一です",
        }
    }

    pub fn lbl_different(&self) -> &'static str {
        match self.locale {
            Locale::En => "The files are different",
            Locale::Cs => "Soubory se liší",
            Locale::De => "Die Dateien unterscheiden sich",
            Locale::Es => "Los archivos son diferentes",
            Locale::Fr => "Les fichiers sont différents",
            Locale::It => "I file sono diversi",
            Locale::Pl => "Pliki się różnią",
            Locale::Pt => "Os ficheiros são diferentes",
            Locale::Zh => "文件存在差异",
            Locale::Ja => "ファイルは異なります",
        }
    }

    pub fn lbl_binary_notice(&self) -> &'static str {
        match self.locale {
            Locale::En => "Binary files (visual text diff unavailable)",
            Locale::Cs => "Binární soubory (textový diff není k dispozici)",
            Locale::De => "Binärdateien (kein Text-Diff verfügbar)",
            Locale::Es => "Archivos binarios (diferencia de texto no disponible)",
            Locale::Fr => "Fichiers binaires (diff texte non disponible)",
            Locale::It => "File binari (diff di testo non disponibile)",
            Locale::Pl => "Pliki binarne (brak podglądu różnic tekstowych)",
            Locale::Pt => "Ficheiros binários (diferença de texto indisponível)",
            Locale::Zh => "二进制文件（无法显示文本差异）",
            Locale::Ja => "バイナリファイル（テキスト差分は利用できません）",
        }
    }

    pub fn lbl_differences_count(&self) -> &'static str {
        match self.locale {
            Locale::En => "Differences found:",
            Locale::Cs => "Nalezeno rozdílů:",
            Locale::De => "Gefundene Unterschiede:",
            Locale::Es => "Diferencias encontradas:",
            Locale::Fr => "Différences trouvées :",
            Locale::It => "Differenze trovate:",
            Locale::Pl => "Znalezione różnice:",
            Locale::Pt => "Diferenças encontradas:",
            Locale::Zh => "发现的差异：",
            Locale::Ja => "見つかった差異：",
        }
    }

    pub fn btn_open_external_diff(&self) -> &'static str {
        match self.locale {
            Locale::En => "Open in External Diff Tool",
            Locale::Cs => "Otevřít v externím nástroji",
            Locale::De => "In externem Diff-Tool öffnen",
            Locale::Es => "Abrir en herramienta externa",
            Locale::Fr => "Ouvrir dans l'outil externe",
            Locale::It => "Apri nello strumento esterno",
            Locale::Pl => "Otwórz w zewnętrznym narzędziu",
            Locale::Pt => "Abrir em ferramenta externa",
            Locale::Zh => "在外部比较工具中打开",
            Locale::Ja => "外部差分ツールで開く",
        }
    }

    pub fn menu_compare_files(&self) -> &'static str {
        match self.locale {
            Locale::En => "Compare by Content...",
            Locale::Cs => "Porovnat podle obsahu...",
            Locale::De => "Nach Inhalt vergleichen...",
            Locale::Es => "Comparar por contenido...",
            Locale::Fr => "Comparer par contenu...",
            Locale::It => "Confronta per contenuto...",
            Locale::Pl => "Porównaj według zawartości...",
            Locale::Pt => "Comparar por conteúdo...",
            Locale::Zh => "按内容比较...",
            Locale::Ja => "内容で比較...",
        }
    }

    pub fn lbl_password_optional(&self) -> &'static str {
        match self.locale {
            Locale::En => "Password (optional):",
            Locale::Cs => "Heslo (volitelné):",
            Locale::De => "Passwort (optional):",
            Locale::Es => "Contraseña (opcional):",
            Locale::Fr => "Mot de passe (facultatif) :",
            Locale::It => "Password (facoltativa):",
            Locale::Pl => "Hasło (opcjonalnie):",
            Locale::Pt => "Palavra-passe (opcional):",
            Locale::Zh => "密码（可选）：",
            Locale::Ja => "パスワード（省略可能）：",
        }
    }

    pub fn lbl_show_password(&self) -> &'static str {
        match self.locale {
            Locale::En => "Show",
            Locale::Cs => "Zobrazit",
            Locale::De => "Anzeigen",
            Locale::Es => "Mostrar",
            Locale::Fr => "Afficher",
            Locale::It => "Mostra",
            Locale::Pl => "Pokaż",
            Locale::Pt => "Mostrar",
            Locale::Zh => "显示",
            Locale::Ja => "表示",
        }
    }
    pub fn menu_disk_usage(&self) -> &'static str {
        match self.locale {
            Locale::En => "Disk Usage Analyzer...",
            Locale::Cs => "Využití disku...",
            Locale::De => "Speicherplatzanalyse...",
            Locale::Es => "Analizador de espacio...",
            Locale::Fr => "Analyseur d'espace disque...",
            Locale::It => "Analizzatore spazio...",
            Locale::Pl => "Analizator miejsca na dysku...",
            Locale::Pt => "Analisador de espaço...",
            Locale::Zh => "磁盘空间分析器...",
            Locale::Ja => "ディスク使用量アナライザー...",
        }
    }

    pub fn modal_disk_usage_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Disk Usage Analyzer",
            Locale::Cs => "Využití disku",
            Locale::De => "Speicherplatzanalyse",
            Locale::Es => "Uso de disco",
            Locale::Fr => "Utilisation du disque",
            Locale::It => "Uso del disco",
            Locale::Pl => "Użycie dysku",
            Locale::Pt => "Uso do disco",
            Locale::Zh => "磁盘使用情况",
            Locale::Ja => "ディスク使用状況",
        }
    }

    pub fn tab_directory_tree(&self) -> &'static str {
        match self.locale {
            Locale::En => "Folder Tree",
            Locale::Cs => "Strom složek",
            Locale::De => "Verzeichnisstruktur",
            Locale::Es => "Árbol de carpetas",
            Locale::Fr => "Arborescence",
            Locale::It => "Struttura cartelle",
            Locale::Pl => "Drzewo folderów",
            Locale::Pt => "Árvore de pastas",
            Locale::Zh => "文件夹树",
            Locale::Ja => "フォルダー ツリー",
        }
    }

    pub fn tab_file_extensions(&self) -> &'static str {
        match self.locale {
            Locale::En => "File Extensions",
            Locale::Cs => "Typy souborů / Přípony",
            Locale::De => "Dateierweiterungen",
            Locale::Es => "Extensiones",
            Locale::Fr => "Extensions de fichiers",
            Locale::It => "Estensioni file",
            Locale::Pl => "Rozszerzenia plików",
            Locale::Pt => "Extensões",
            Locale::Zh => "文件扩展名",
            Locale::Ja => "ファイル拡張子",
        }
    }

    pub fn tab_top_files(&self) -> &'static str {
        match self.locale {
            Locale::En => "Top 100 Largest Files",
            Locale::Cs => "Top 100 největších souborů",
            Locale::De => "Top 100 größte Dateien",
            Locale::Es => "Top 100 archivos más grandes",
            Locale::Fr => "Top 100 des plus gros fichiers",
            Locale::It => "Top 100 file più grandi",
            Locale::Pl => "Top 100 największych plików",
            Locale::Pt => "Top 100 maiores ficheiros",
            Locale::Zh => "最大的 100 个文件",
            Locale::Ja => "最大ファイル Top 100",
        }
    }

    pub fn btn_expand_all(&self) -> &'static str {
        match self.locale {
            Locale::En => "Expand All",
            Locale::Cs => "Rozbalit vše",
            Locale::De => "Alle ausklappen",
            Locale::Es => "Expandir todo",
            Locale::Fr => "Tout développer",
            Locale::It => "Espandi tutto",
            Locale::Pl => "Rozwiń wszystko",
            Locale::Pt => "Expandir tudo",
            Locale::Zh => "展开全部",
            Locale::Ja => "すべて展開",
        }
    }

    pub fn btn_collapse_all(&self) -> &'static str {
        match self.locale {
            Locale::En => "Collapse All",
            Locale::Cs => "Sbalit vše",
            Locale::De => "Alle einklappen",
            Locale::Es => "Contraer todo",
            Locale::Fr => "Tout réduire",
            Locale::It => "Comprimi tutto",
            Locale::Pl => "Zwiń wszystko",
            Locale::Pt => "Recolher tudo",
            Locale::Zh => "折叠全部",
            Locale::Ja => "すべて折りたたむ",
        }
    }

    pub fn btn_open_in_panel(&self) -> &'static str {
        match self.locale {
            Locale::En => "Open in Pane",
            Locale::Cs => "Otevřít v panelu",
            Locale::De => "Im Bereich öffnen",
            Locale::Es => "Abrir en panel",
            Locale::Fr => "Ouvrir dans le panneau",
            Locale::It => "Apri nel pannello",
            Locale::Pl => "Otwórz w panelu",
            Locale::Pt => "Abrir no painel",
            Locale::Zh => "在窗格中打开",
            Locale::Ja => "ペインで開く",
        }
    }

    pub fn btn_move_to_trash(&self) -> &'static str {
        match self.locale {
            Locale::En => "Move to Trash",
            Locale::Cs => "Přesunout do koše",
            Locale::De => "In den Papierkorb",
            Locale::Es => "Mover a la papelera",
            Locale::Fr => "Placer dans la corbeille",
            Locale::It => "Sposta nel cestino",
            Locale::Pl => "Przenieś do kosza",
            Locale::Pt => "Mover para o lixo",
            Locale::Zh => "移至废纸篓",
            Locale::Ja => "ゴミ箱へ移動",
        }
    }

    pub fn col_usage(&self) -> &'static str {
        match self.locale {
            Locale::En => "Usage",
            Locale::Cs => "Využití",
            Locale::De => "Belegung",
            Locale::Es => "Uso",
            Locale::Fr => "Utilisation",
            Locale::It => "Utilizzo",
            Locale::Pl => "Użycie",
            Locale::Pt => "Uso",
            Locale::Zh => "占用",
            Locale::Ja => "使用量",
        }
    }

    pub fn lbl_scanning_status(&self) -> &'static str {
        match self.locale {
            Locale::En => "Scanning:",
            Locale::Cs => "Skenování:",
            Locale::De => "Scannen:",
            Locale::Es => "Escaneando:",
            Locale::Fr => "Analyse en cours :",
            Locale::It => "Scansione:",
            Locale::Pl => "Skanowanie:",
            Locale::Pt => "A analisar:",
            Locale::Zh => "扫描中：",
            Locale::Ja => "スキャン中：",
        }
    }

    pub fn btn_rescan(&self) -> &'static str {
        match self.locale {
            Locale::En => "Rescan",
            Locale::Cs => "Znovu načíst",
            Locale::De => "Neu laden",
            Locale::Es => "Reescanear",
            Locale::Fr => "Réanalyser",
            Locale::It => "Rianalizza",
            Locale::Pl => "Skanuj ponownie",
            Locale::Pt => "Analisar novamente",
            Locale::Zh => "重新扫描",
            Locale::Ja => "再スキャン",
        }
    }

    pub fn lbl_total(&self) -> &'static str {
        match self.locale {
            Locale::En => "Total:",
            Locale::Cs => "Celkem:",
            Locale::De => "Gesamt:",
            Locale::Es => "Total:",
            Locale::Fr => "Total :",
            Locale::It => "Totale:",
            Locale::Pl => "Łącznie:",
            Locale::Pt => "Total:",
            Locale::Zh => "总计：",
            Locale::Ja => "合計：",
        }
    }

    pub fn lbl_files(&self) -> &'static str {
        match self.locale {
            Locale::En => "Files:",
            Locale::Cs => "Souborů:",
            Locale::De => "Dateien:",
            Locale::Es => "Archivos:",
            Locale::Fr => "Fichiers :",
            Locale::It => "File:",
            Locale::Pl => "Plików:",
            Locale::Pt => "Ficheiros:",
            Locale::Zh => "文件数：",
            Locale::Ja => "ファイル数：",
        }
    }

    pub fn lbl_folders(&self) -> &'static str {
        match self.locale {
            Locale::En => "Folders:",
            Locale::Cs => "Složek:",
            Locale::De => "Ordner:",
            Locale::Es => "Carpetas:",
            Locale::Fr => "Dossiers :",
            Locale::It => "Cartelle:",
            Locale::Pl => "Folderów:",
            Locale::Pt => "Pastas:",
            Locale::Zh => "文件夹数：",
            Locale::Ja => "フォルダー数：",
        }
    }

    pub fn lbl_scanning_files_count(&self, count: usize, bytes_str: &str) -> String {
        match self.locale {
            Locale::En => format!("Scanning: {} files ({})", count, bytes_str),
            Locale::Cs => format!("Skenuji: {} souborů ({})", count, bytes_str),
            Locale::De => format!("Scanne: {} Dateien ({})", count, bytes_str),
            Locale::Es => format!("Escaneando: {} archivos ({})", count, bytes_str),
            Locale::Fr => format!("Analyse : {} fichiers ({})", count, bytes_str),
            Locale::It => format!("Scansione: {} file ({})", count, bytes_str),
            Locale::Pl => format!("Skanowanie: {} plików ({})", count, bytes_str),
            Locale::Pt => format!("A analisar: {} ficheiros ({})", count, bytes_str),
            Locale::Zh => format!("正在扫描：{} 个文件 ({})", count, bytes_str),
            Locale::Ja => format!("スキャン中: {} ファイル ({})", count, bytes_str),
        }
    }

    pub fn lbl_scan_completed(&self) -> &'static str {
        match self.locale {
            Locale::En => "Scan completed",
            Locale::Cs => "Skenování dokončeno",
            Locale::De => "Scan abgeschlossen",
            Locale::Es => "Escaneo completado",
            Locale::Fr => "Analyse terminée",
            Locale::It => "Scansione completata",
            Locale::Pl => "Skanowanie ukończone",
            Locale::Pt => "Análise concluída",
            Locale::Zh => "扫描完成",
            Locale::Ja => "スキャン完了",
        }
    }

    pub fn cat_build(&self) -> &'static str {
        match self.locale {
            Locale::En => "Build",
            Locale::Cs => "Sestavení",
            Locale::De => "Build",
            Locale::Es => "Compilación",
            Locale::Fr => "Build",
            Locale::It => "Build",
            Locale::Pl => "Kompilacja",
            Locale::Pt => "Build",
            Locale::Zh => "构建产物",
            Locale::Ja => "ビルド",
        }
    }

    pub fn cat_dependencies(&self) -> &'static str {
        match self.locale {
            Locale::En => "Dependencies",
            Locale::Cs => "Závislosti",
            Locale::De => "Abhängigkeiten",
            Locale::Es => "Dependencias",
            Locale::Fr => "Dépendances",
            Locale::It => "Dipendenze",
            Locale::Pl => "Zależności",
            Locale::Pt => "Dependências",
            Locale::Zh => "依赖项",
            Locale::Ja => "依存関係",
        }
    }

    pub fn cat_archives(&self) -> &'static str {
        match self.locale {
            Locale::En => "Archives",
            Locale::Cs => "Archivy",
            Locale::De => "Archive",
            Locale::Es => "Archivos comprimidos",
            Locale::Fr => "Archives",
            Locale::It => "Archivi",
            Locale::Pl => "Archiwa",
            Locale::Pt => "Ficheiros compactados",
            Locale::Zh => "压缩文件",
            Locale::Ja => "アーカイブ",
        }
    }

    pub fn cat_git(&self) -> &'static str {
        match self.locale {
            Locale::En => "Git Repositories",
            Locale::Cs => "Git repozitáře",
            Locale::De => "Git-Repositories",
            Locale::Es => "Repositorios Git",
            Locale::Fr => "Dépôts Git",
            Locale::It => "Repository Git",
            Locale::Pl => "Repozytoria Git",
            Locale::Pt => "Repositórios Git",
            Locale::Zh => "Git 仓库",
            Locale::Ja => "Git リポジトリ",
        }
    }

    pub fn cat_media(&self) -> &'static str {
        match self.locale {
            Locale::En => "Media",
            Locale::Cs => "Média",
            Locale::De => "Medien",
            Locale::Es => "Multimedia",
            Locale::Fr => "Médias",
            Locale::It => "File multimediali",
            Locale::Pl => "Multimedia",
            Locale::Pt => "Multimédia",
            Locale::Zh => "媒体文件",
            Locale::Ja => "メディア",
        }
    }

    pub fn cat_other(&self) -> &'static str {
        match self.locale {
            Locale::En => "Other",
            Locale::Cs => "Ostatní",
            Locale::De => "Sonstiges",
            Locale::Es => "Otros",
            Locale::Fr => "Autre",
            Locale::It => "Altro",
            Locale::Pl => "Inne",
            Locale::Pt => "Outros",
            Locale::Zh => "其他",
            Locale::Ja => "その他",
        }
    }

    pub fn lbl_analyzing_disk_space(&self) -> &'static str {
        match self.locale {
            Locale::En => "Analyzing disk space usage...",
            Locale::Cs => "Probíhá analýza obsazeného prostoru...",
            Locale::De => "Speicherplatzbelegung wird analysiert...",
            Locale::Es => "Analizando uso de espacio en disco...",
            Locale::Fr => "Analyse de l'espace disque en cours...",
            Locale::It => "Analisi dello spazio su disco in corso...",
            Locale::Pl => "Trwa analiza zajętości dysku...",
            Locale::Pt => "A analisar espaço em disco...",
            Locale::Zh => "正在分析磁盘空间使用情况...",
            Locale::Ja => "ディスク容量を分析中...",
        }
    }

    pub fn lbl_current(&self) -> &'static str {
        match self.locale {
            Locale::En => "Current:",
            Locale::Cs => "Aktuálně:",
            Locale::De => "Aktuell:",
            Locale::Es => "Actual:",
            Locale::Fr => "Actuel :",
            Locale::It => "Attuale:",
            Locale::Pl => "Aktualnie:",
            Locale::Pt => "Atual:",
            Locale::Zh => "当前：",
            Locale::Ja => "現在：",
        }
    }

    pub fn lbl_scanned_folders_count(&self, count: usize) -> String {
        match self.locale {
            Locale::En => format!("📁 Scanned: {} folders", count),
            Locale::Cs => format!("📁 Prohledáno: {} složek", count),
            Locale::De => format!("📁 Durchsucht: {} Ordner", count),
            Locale::Es => format!("📁 Exploradas: {} carpetas", count),
            Locale::Fr => format!("📁 Analysés : {} dossiers", count),
            Locale::It => format!("📁 Scansionate: {} cartelle", count),
            Locale::Pl => format!("📁 Przeszukano: {} folderów", count),
            Locale::Pt => format!("📁 Analisadas: {} pastas", count),
            Locale::Zh => format!("📁 已扫描：{} 个文件夹", count),
            Locale::Ja => format!("📁 スキャン済み: {} フォルダー", count),
        }
    }

    pub fn lbl_scanned_files_count(&self, count: usize) -> String {
        match self.locale {
            Locale::En => format!("📄 Found: {} files", count),
            Locale::Cs => format!("📄 Nalezeno: {} souborů", count),
            Locale::De => format!("📄 Gefunden: {} Dateien", count),
            Locale::Es => format!("📄 Encontrados: {} archivos", count),
            Locale::Fr => format!("📄 Trouvés : {} fichiers", count),
            Locale::It => format!("📄 Trovati: {} file", count),
            Locale::Pl => format!("📄 Znaleziono: {} plików", count),
            Locale::Pt => format!("📄 Encontrados: {} ficheiros", count),
            Locale::Zh => format!("📄 已发现：{} 个文件", count),
            Locale::Ja => format!("📄 発見済み: {} ファイル", count),
        }
    }

    pub fn col_folder_or_file(&self) -> &'static str {
        match self.locale {
            Locale::En => "Folder / File Name",
            Locale::Cs => "Název složky / souboru",
            Locale::De => "Ordner- / Dateiname",
            Locale::Es => "Nombre de carpeta / archivo",
            Locale::Fr => "Nom de dossier / fichier",
            Locale::It => "Nome cartella / file",
            Locale::Pl => "Nazwa folderu / pliku",
            Locale::Pt => "Nome da pasta / ficheiro",
            Locale::Zh => "文件夹 / 文件名称",
            Locale::Ja => "フォルダー / ファイル名",
        }
    }

    pub fn col_share(&self) -> &'static str {
        match self.locale {
            Locale::En => "Share",
            Locale::Cs => "Podíl",
            Locale::De => "Anteil",
            Locale::Es => "Porcentaje",
            Locale::Fr => "Part",
            Locale::It => "Quota",
            Locale::Pl => "Udział",
            Locale::Pt => "Percentagem",
            Locale::Zh => "占比",
            Locale::Ja => "割合",
        }
    }

    pub fn col_files(&self) -> &'static str {
        match self.locale {
            Locale::En => "Files",
            Locale::Cs => "Souborů",
            Locale::De => "Dateien",
            Locale::Es => "Archivos",
            Locale::Fr => "Fichiers",
            Locale::It => "File",
            Locale::Pl => "Plików",
            Locale::Pt => "Ficheiros",
            Locale::Zh => "文件数",
            Locale::Ja => "ファイル数",
        }
    }

    pub fn col_extension(&self) -> &'static str {
        match self.locale {
            Locale::En => "Extension",
            Locale::Cs => "Přípona",
            Locale::De => "Erweiterung",
            Locale::Es => "Extensión",
            Locale::Fr => "Extension",
            Locale::It => "Estensione",
            Locale::Pl => "Rozszerzenie",
            Locale::Pt => "Extensão",
            Locale::Zh => "扩展名",
            Locale::Ja => "拡張子",
        }
    }

    pub fn col_category_description(&self) -> &'static str {
        match self.locale {
            Locale::En => "Category / Description",
            Locale::Cs => "Kategorie / Popis",
            Locale::De => "Kategorie / Beschreibung",
            Locale::Es => "Categoría / Descripción",
            Locale::Fr => "Catégorie / Description",
            Locale::It => "Categoria / Descrizione",
            Locale::Pl => "Kategoria / Opis",
            Locale::Pt => "Categoria / Descrição",
            Locale::Zh => "分类 / 描述",
            Locale::Ja => "カテゴリ / 説明",
        }
    }

    pub fn col_total_size(&self) -> &'static str {
        match self.locale {
            Locale::En => "Total Size",
            Locale::Cs => "Celková velikost",
            Locale::De => "Gesamtgröße",
            Locale::Es => "Tamaño total",
            Locale::Fr => "Taille totale",
            Locale::It => "Dimensione totale",
            Locale::Pl => "Rozmiar całkowity",
            Locale::Pt => "Tamanho total",
            Locale::Zh => "总大小",
            Locale::Ja => "合計サイズ",
        }
    }

    pub fn col_file_count(&self) -> &'static str {
        match self.locale {
            Locale::En => "File Count",
            Locale::Cs => "Počet souborů",
            Locale::De => "Dateianzahl",
            Locale::Es => "Cantidad de archivos",
            Locale::Fr => "Nombre de fichiers",
            Locale::It => "Numero di file",
            Locale::Pl => "Liczba plików",
            Locale::Pt => "Contagem de ficheiros",
            Locale::Zh => "文件数量",
            Locale::Ja => "ファイル数",
        }
    }

    pub fn col_file_name(&self) -> &'static str {
        match self.locale {
            Locale::En => "File Name",
            Locale::Cs => "Název souboru",
            Locale::De => "Dateiname",
            Locale::Es => "Nombre del archivo",
            Locale::Fr => "Nom du fichier",
            Locale::It => "Nome file",
            Locale::Pl => "Nazwa pliku",
            Locale::Pt => "Nome do ficheiro",
            Locale::Zh => "文件名",
            Locale::Ja => "ファイル名",
        }
    }

    pub fn col_path(&self) -> &'static str {
        match self.locale {
            Locale::En => "Path",
            Locale::Cs => "Cesta",
            Locale::De => "Pfad",
            Locale::Es => "Ruta",
            Locale::Fr => "Chemin",
            Locale::It => "Percorso",
            Locale::Pl => "Ścieżka",
            Locale::Pt => "Caminho",
            Locale::Zh => "路径",
            Locale::Ja => "パス",
        }
    }

    pub fn col_date_modified(&self) -> &'static str {
        match self.locale {
            Locale::En => "Date Modified",
            Locale::Cs => "Datum změny",
            Locale::De => "Änderungsdatum",
            Locale::Es => "Fecha de modificación",
            Locale::Fr => "Date de modification",
            Locale::It => "Data di modifica",
            Locale::Pl => "Data modyfikacji",
            Locale::Pt => "Data de modificação",
            Locale::Zh => "修改日期",
            Locale::Ja => "更新日時",
        }
    }

    pub fn lbl_selected(&self) -> &'static str {
        match self.locale {
            Locale::En => "Selected:",
            Locale::Cs => "Vybráno:",
            Locale::De => "Ausgewählt:",
            Locale::Es => "Seleccionado:",
            Locale::Fr => "Sélectionné :",
            Locale::It => "Selezionato:",
            Locale::Pl => "Wybrano:",
            Locale::Pt => "Selecionado:",
            Locale::Zh => "已选：",
            Locale::Ja => "選択中：",
        }
    }

    pub fn btn_close(&self) -> &'static str {
        match self.locale {
            Locale::En => "Close",
            Locale::Cs => "Zavřít",
            Locale::De => "Schließen",
            Locale::Es => "Cerrar",
            Locale::Fr => "Fermer",
            Locale::It => "Chiudi",
            Locale::Pl => "Zamknij",
            Locale::Pt => "Fechar",
            Locale::Zh => "关闭",
            Locale::Ja => "閉じる",
        }
    }

    pub fn ext_category_name(&self, cat: &str) -> &'static str {
        match cat {
            "Source Code" => match self.locale {
                Locale::En => "Source Code",
                Locale::Cs => "Zdrojový kód",
                Locale::De => "Quellcode",
                Locale::Es => "Código fuente",
                Locale::Fr => "Code source",
                Locale::It => "Codice sorgente",
                Locale::Pl => "Kod źródłowy",
                Locale::Pt => "Código-fonte",
                Locale::Zh => "源代码",
                Locale::Ja => "ソースコード",
            },
            "Build / Objects" => match self.locale {
                Locale::En => "Build / Objects",
                Locale::Cs => "Sestavení / Objekty",
                Locale::De => "Build / Objekte",
                Locale::Es => "Compilación / Objetos",
                Locale::Fr => "Build / Objets",
                Locale::It => "Build / Oggetti",
                Locale::Pl => "Kompilacja / Obiekty",
                Locale::Pt => "Build / Objetos",
                Locale::Zh => "构建 / 目标文件",
                Locale::Ja => "ビルド / オブジェクト",
            },
            "Archives & Disk Images" => match self.locale {
                Locale::En => "Archives & Disk Images",
                Locale::Cs => "Archivy a obrazy disků",
                Locale::De => "Archive & Datenträgerabbilder",
                Locale::Es => "Archivos e imágenes de disco",
                Locale::Fr => "Archives & Images disque",
                Locale::It => "Archivi e immagini disco",
                Locale::Pl => "Archiwa i obrazy dysków",
                Locale::Pt => "Ficheiros e imagens de disco",
                Locale::Zh => "压缩包与磁盘镜像",
                Locale::Ja => "アーカイブ & ディスクイメージ",
            },
            "Media / Video & Audio" => match self.locale {
                Locale::En => "Media (Audio & Video)",
                Locale::Cs => "Média (Audio a video)",
                Locale::De => "Medien (Audio & Video)",
                Locale::Es => "Multimedia (Audio y vídeo)",
                Locale::Fr => "Médias (Audio & Vidéo)",
                Locale::It => "File multimediali (Audio e video)",
                Locale::Pl => "Multimedia (Audio i wideo)",
                Locale::Pt => "Multimédia (Áudio e vídeo)",
                Locale::Zh => "音视频媒体",
                Locale::Ja => "メディア (音声 & 映像)",
            },
            "Images" => match self.locale {
                Locale::En => "Images",
                Locale::Cs => "Obrázky",
                Locale::De => "Bilder",
                Locale::Es => "Imágenes",
                Locale::Fr => "Images",
                Locale::It => "Immagini",
                Locale::Pl => "Obrazy",
                Locale::Pt => "Imagens",
                Locale::Zh => "图像",
                Locale::Ja => "画像",
            },
            "Documents" => match self.locale {
                Locale::En => "Documents",
                Locale::Cs => "Dokumenty",
                Locale::De => "Dokumente",
                Locale::Es => "Documentos",
                Locale::Fr => "Documents",
                Locale::It => "Documenti",
                Locale::Pl => "Dokumenty",
                Locale::Pt => "Documentos",
                Locale::Zh => "文档",
                Locale::Ja => "ドキュメント",
            },
            "(no extension)" => match self.locale {
                Locale::En => "(no extension)",
                Locale::Cs => "(bez přípony)",
                Locale::De => "(keine Erweiterung)",
                Locale::Es => "(sin extensión)",
                Locale::Fr => "(sans extension)",
                Locale::It => "(nessuna estensione)",
                Locale::Pl => "(bez rozszerzenia)",
                Locale::Pt => "(sem extensão)",
                Locale::Zh => "(无扩展名)",
                Locale::Ja => "(拡張子なし)",
            },
            _ => match self.locale {
                Locale::En => "Other",
                Locale::Cs => "Ostatní",
                Locale::De => "Sonstiges",
                Locale::Es => "Otros",
                Locale::Fr => "Autre",
                Locale::It => "Altro",
                Locale::Pl => "Inne",
                Locale::Pt => "Outros",
                Locale::Zh => "其他",
                Locale::Ja => "その他",
            },
        }
    }

    // --- v0.5.0: Tabs ---
    pub fn new_tab(&self) -> &'static str {
        match self.locale {
            Locale::En => "New Tab",
            Locale::Cs => "Nová karta",
            Locale::De => "Neuer Tab",
            Locale::Es => "Nueva pestaña",
            Locale::Fr => "Nouvel onglet",
            Locale::It => "Nuova scheda",
            Locale::Pl => "Nowa karta",
            Locale::Pt => "Nova aba",
            Locale::Zh => "新建标签页",
            Locale::Ja => "新規タブ",
        }
    }

    pub fn close_tab(&self) -> &'static str {
        match self.locale {
            Locale::En => "Close Tab",
            Locale::Cs => "Zavřít kartu",
            Locale::De => "Tab schließen",
            Locale::Es => "Cerrar pestaña",
            Locale::Fr => "Fermer l'onglet",
            Locale::It => "Chiudi scheda",
            Locale::Pl => "Zamknij kartę",
            Locale::Pt => "Fechar aba",
            Locale::Zh => "关闭标签页",
            Locale::Ja => "タブを閉じる",
        }
    }

    // --- v0.5.0: File Preview / Quick Look ---
    pub fn preview_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Preview",
            Locale::Cs => "Náhled",
            Locale::De => "Vorschau",
            Locale::Es => "Vista previa",
            Locale::Fr => "Aperçu",
            Locale::It => "Anteprima",
            Locale::Pl => "Podgląd",
            Locale::Pt => "Pré-visualização",
            Locale::Zh => "预览",
            Locale::Ja => "プレビュー",
        }
    }

    pub fn quick_look(&self) -> &'static str {
        match self.locale {
            Locale::En => "Quick Look",
            Locale::Cs => "Rychlý náhled",
            Locale::De => "Übersicht",
            Locale::Es => "Vista rápida",
            Locale::Fr => "Coup d'œil",
            Locale::It => "Visualizzazione rapida",
            Locale::Pl => "Szybki podgląd",
            Locale::Pt => "Visualização rápida",
            Locale::Zh => "快速查看",
            Locale::Ja => "クイックルック",
        }
    }

    pub fn preview_truncated(&self) -> &'static str {
        match self.locale {
            Locale::En => "File truncated — showing first portion only",
            Locale::Cs => "Soubor byl zkrácen — zobrazuje se pouze první část",
            Locale::De => "Datei gekürzt — nur der erste Teil wird angezeigt",
            Locale::Es => "Archivo truncado — mostrando solo la primera parte",
            Locale::Fr => "Fichier tronqué — seule la première partie est affichée",
            Locale::It => "File troncato — viene mostrata solo la prima parte",
            Locale::Pl => "Plik został skrócony — wyświetlana jest tylko pierwsza część",
            Locale::Pt => "Arquivo truncado — exibindo apenas a primeira parte",
            Locale::Zh => "文件已截断 — 仅显示前一部分内容",
            Locale::Ja => "ファイルは省略されました — 先頭部分のみ表示しています",
        }
    }

    pub fn preview_loading(&self) -> &'static str {
        match self.locale {
            Locale::En => "Loading preview...",
            Locale::Cs => "Načítání náhledu...",
            Locale::De => "Vorschau wird geladen...",
            Locale::Es => "Cargando vista previa...",
            Locale::Fr => "Chargement de l'aperçu...",
            Locale::It => "Caricamento anteprima...",
            Locale::Pl => "Ładowanie podglądu...",
            Locale::Pt => "Carregando pré-visualização...",
            Locale::Zh => "正在加载预览...",
            Locale::Ja => "プレビューを読み込み中...",
        }
    }

    pub fn preview_binary_hint(&self) -> &'static str {
        match self.locale {
            Locale::En => "Binary file cannot be previewed as text. Download it to inspect.",
            Locale::Cs => "Binární soubor nelze zobrazit jako text. Stáhněte jej pro prohlédnutí.",
            Locale::De => "Binärdatei kann nicht als Text angezeigt werden. Zum Ansehen herunterladen.",
            Locale::Es => "El archivo binario no se puede previsualizar como texto. Descárguelo para inspeccionarlo.",
            Locale::Fr => "Le fichier binaire ne peut pas être prévisualisé en texte. Téléchargez-le pour l'examiner.",
            Locale::It => "Il file binario non può essere visualizzato come testo. Scaricalo per ispezionarlo.",
            Locale::Pl => "Pliku binarnego nie można wyświetlić jako tekstu. Pobierz go, aby sprawdzić.",
            Locale::Pt => "O arquivo binário não pode ser visualizado como texto. Baixe-o para inspecionar.",
            Locale::Zh => "二进制文件无法作为文本预览，请下载后查看。",
            Locale::Ja => "バイナリファイルはテキストとしてプレビューできません。ダウンロードして確認してください。",
        }
    }

    // --- v0.5.0: Terminal & Live Tail ---
    pub fn open_in_terminal(&self) -> &'static str {
        match self.locale {
            Locale::En => "Open in Terminal",
            Locale::Cs => "Otevřít v terminálu",
            Locale::De => "Im Terminal öffnen",
            Locale::Es => "Abrir en Terminal",
            Locale::Fr => "Ouvrir dans le Terminal",
            Locale::It => "Apri nel Terminale",
            Locale::Pl => "Otwórz w Terminalu",
            Locale::Pt => "Abrir no Terminal",
            Locale::Zh => "在终端中打开",
            Locale::Ja => "ターミナルで開く",
        }
    }

    pub fn live_tail(&self) -> &'static str {
        match self.locale {
            Locale::En => "Live Tail",
            Locale::Cs => "Živý výpis (Live Tail)",
            Locale::De => "Live-Verfolgung (Tail)",
            Locale::Es => "Seguimiento en vivo (Tail)",
            Locale::Fr => "Suivi en direct (Tail)",
            Locale::It => "Monitoraggio in tempo reale (Tail)",
            Locale::Pl => "Śledzenie na żywo (Tail)",
            Locale::Pt => "Monitoramento ao vivo (Tail)",
            Locale::Zh => "实时追踪 (Live Tail)",
            Locale::Ja => "ライブテール (Tail)",
        }
    }

    pub fn tail_pause(&self) -> &'static str {
        match self.locale {
            Locale::En => "Pause",
            Locale::Cs => "Pozastavit",
            Locale::De => "Pause",
            Locale::Es => "Pausar",
            Locale::Fr => "Pause",
            Locale::It => "Pausa",
            Locale::Pl => "Wstrzymaj",
            Locale::Pt => "Pausar",
            Locale::Zh => "暂停",
            Locale::Ja => "一時停止",
        }
    }

    pub fn tail_resume(&self) -> &'static str {
        match self.locale {
            Locale::En => "Resume",
            Locale::Cs => "Pokračovat",
            Locale::De => "Fortsetzen",
            Locale::Es => "Reanudar",
            Locale::Fr => "Reprendre",
            Locale::It => "Riprendi",
            Locale::Pl => "Wznów",
            Locale::Pt => "Retomar",
            Locale::Zh => "继续",
            Locale::Ja => "再開",
        }
    }

    pub fn tail_stop(&self) -> &'static str {
        match self.locale {
            Locale::En => "Stop",
            Locale::Cs => "Zastavit",
            Locale::De => "Stopp",
            Locale::Es => "Detener",
            Locale::Fr => "Arrêter",
            Locale::It => "Interrompi",
            Locale::Pl => "Zatrzymaj",
            Locale::Pt => "Parar",
            Locale::Zh => "停止",
            Locale::Ja => "停止",
        }
    }

    pub fn tail_empty(&self) -> &'static str {
        match self.locale {
            Locale::En => "Waiting for new output...",
            Locale::Cs => "Čekání na nový výstup...",
            Locale::De => "Warte auf neue Ausgabe...",
            Locale::Es => "Esperando nueva salida...",
            Locale::Fr => "En attente de nouvelles lignes...",
            Locale::It => "In attesa di nuovo output...",
            Locale::Pl => "Oczekiwanie na nowe dane...",
            Locale::Pt => "Aguardando nova saída...",
            Locale::Zh => "正在等待新输出...",
            Locale::Ja => "新しい出力を待機中...",
        }
    }

    pub fn tail_follow_file(&self) -> &'static str {
        match self.locale {
            Locale::En => "Follow File",
            Locale::Cs => "Sledovat soubor",
            Locale::De => "Datei verfolgen",
            Locale::Es => "Seguir archivo",
            Locale::Fr => "Suivre le fichier",
            Locale::It => "Segui file",
            Locale::Pl => "Śledź plik",
            Locale::Pt => "Acompanhar arquivo",
            Locale::Zh => "追踪文件",
            Locale::Ja => "ファイルを追跡",
        }
    }

    // --- v0.5.0: Symlinks ---
    pub fn create_symlink(&self) -> &'static str {
        match self.locale {
            Locale::En => "Create Symlink",
            Locale::Cs => "Vytvořit symbolický odkaz",
            Locale::De => "Symlink erstellen",
            Locale::Es => "Crear enlace simbólico",
            Locale::Fr => "Créer un lien symbolique",
            Locale::It => "Crea collegamento simbolico",
            Locale::Pl => "Utwórz dowiązanie symboliczne",
            Locale::Pt => "Criar link simbólico",
            Locale::Zh => "创建符号链接",
            Locale::Ja => "シンボリックリンクを作成",
        }
    }

    pub fn symlink_target(&self) -> &'static str {
        match self.locale {
            Locale::En => "Target Path",
            Locale::Cs => "Cílová cesta",
            Locale::De => "Zielpfad",
            Locale::Es => "Ruta de destino",
            Locale::Fr => "Chemin cible",
            Locale::It => "Percorso di destinazione",
            Locale::Pl => "Ścieżka docelowa",
            Locale::Pt => "Caminho de destino",
            Locale::Zh => "目标路径",
            Locale::Ja => "リンク先パス",
        }
    }

    pub fn symlink_name(&self) -> &'static str {
        match self.locale {
            Locale::En => "Link Name",
            Locale::Cs => "Název odkazu",
            Locale::De => "Link-Name",
            Locale::Es => "Nombre del enlace",
            Locale::Fr => "Nom du lien",
            Locale::It => "Nome del collegamento",
            Locale::Pl => "Nazwa dowiązania",
            Locale::Pt => "Nome do link",
            Locale::Zh => "链接名称",
            Locale::Ja => "リンク名",
        }
    }

    pub fn follow_symlinks(&self) -> &'static str {
        match self.locale {
            Locale::En => "Follow Symlinks",
            Locale::Cs => "Následovat symbolické odkazy",
            Locale::De => "Symlinks folgen",
            Locale::Es => "Seguir enlaces simbólicos",
            Locale::Fr => "Suivre les liens symboliques",
            Locale::It => "Segui collegamenti simbolici",
            Locale::Pl => "Podążaj za dowiązaniami symbolicznymi",
            Locale::Pt => "Seguir links simbólicos",
            Locale::Zh => "跟随符号链接",
            Locale::Ja => "シンボリックリンクをたどる",
        }
    }

    // --- v0.5.0: SSH / Security ---
    pub fn proxy_jump(&self) -> &'static str {
        match self.locale {
            Locale::En => "ProxyJump (Bastion Host)",
            Locale::Cs => "ProxyJump (skokový server)",
            Locale::De => "ProxyJump (Bastion-Host)",
            Locale::Es => "ProxyJump (host bastión)",
            Locale::Fr => "ProxyJump (hôte bastion)",
            Locale::It => "ProxyJump (host bastion)",
            Locale::Pl => "ProxyJump (host pośredni)",
            Locale::Pt => "ProxyJump (host bastião)",
            Locale::Zh => "ProxyJump（跳板机）",
            Locale::Ja => "ProxyJump（踏み台サーバー）",
        }
    }

    pub fn ssh_key_file(&self) -> &'static str {
        match self.locale {
            Locale::En => "SSH Key File",
            Locale::Cs => "Soubor SSH klíče",
            Locale::De => "SSH-Schlüsseldatei",
            Locale::Es => "Archivo de clave SSH",
            Locale::Fr => "Fichier de clé SSH",
            Locale::It => "File chiave SSH",
            Locale::Pl => "Plik klucza SSH",
            Locale::Pt => "Arquivo de chave SSH",
            Locale::Zh => "SSH 密钥文件",
            Locale::Ja => "SSH 鍵ファイル",
        }
    }

    pub fn browse_key(&self) -> &'static str {
        match self.locale {
            Locale::En => "Browse Key...",
            Locale::Cs => "Vybrat klíč...",
            Locale::De => "Schlüssel wählen...",
            Locale::Es => "Examinar clave...",
            Locale::Fr => "Parcourir la clé...",
            Locale::It => "Sfoglia chiave...",
            Locale::Pl => "Wybierz klucz...",
            Locale::Pt => "Procurar chave...",
            Locale::Zh => "浏览密钥...",
            Locale::Ja => "鍵を参照...",
        }
    }

    pub fn ssh_agent_keys(&self) -> &'static str {
        match self.locale {
            Locale::En => "SSH Agent Keys",
            Locale::Cs => "Klíče v SSH agentovi",
            Locale::De => "SSH-Agent-Schlüssel",
            Locale::Es => "Claves del agente SSH",
            Locale::Fr => "Clés de l'agent SSH",
            Locale::It => "Chiavi dell'agente SSH",
            Locale::Pl => "Klucze agenta SSH",
            Locale::Pt => "Chaves do agente SSH",
            Locale::Zh => "SSH 代理密钥",
            Locale::Ja => "SSH エージェントの鍵",
        }
    }

    pub fn key_perm_warning(&self) -> &'static str {
        match self.locale {
            Locale::En => "Private key permissions are too open (should be 600).",
            Locale::Cs => "Oprávnění soukromého klíče jsou příliš volná (měla by být 600).",
            Locale::De => "Die Berechtigungen des privaten Schlüssels sind zu offen (sollten 600 sein).",
            Locale::Es => "Los permisos de la clave privada son demasiado abiertos (deberían ser 600).",
            Locale::Fr => "Les permissions de la clé privée sont trop permissives (devraient être 600).",
            Locale::It => "I permessi della chiave privata sono troppo aperti (dovrebbero essere 600).",
            Locale::Pl => "Uprawnienia klucza prywatnego są zbyt otwarte (powinny być 600).",
            Locale::Pt => "As permissões da chave privada estão muito abertas (devem ser 600).",
            Locale::Zh => "私钥文件权限过于宽松（建议设置为 600）。",
            Locale::Ja => "秘密鍵のパーミッションが緩すぎます（600 に設定する必要があります）。",
        }
    }

    pub fn fix_permissions(&self) -> &'static str {
        match self.locale {
            Locale::En => "Fix Permissions",
            Locale::Cs => "Opravit oprávnění",
            Locale::De => "Berechtigungen korrigieren",
            Locale::Es => "Corregir permisos",
            Locale::Fr => "Corriger les permissions",
            Locale::It => "Correggi permessi",
            Locale::Pl => "Napraw uprawnienia",
            Locale::Pt => "Corrigir permissões",
            Locale::Zh => "修复权限",
            Locale::Ja => "パーミッションを修復",
        }
    }

    pub fn host_key_title(&self) -> &'static str {
        match self.locale {
            Locale::En => "Host Key Verification",
            Locale::Cs => "Ověření klíče hostitele",
            Locale::De => "Host-Schlüssel-Überprüfung",
            Locale::Es => "Verificación de clave del host",
            Locale::Fr => "Vérification de la clé d'hôte",
            Locale::It => "Verifica chiave dell'host",
            Locale::Pl => "Weryfikacja klucza hosta",
            Locale::Pt => "Verificação de chave do host",
            Locale::Zh => "主机密钥验证",
            Locale::Ja => "ホスト鍵の確認",
        }
    }

    pub fn host_key_unknown_desc(&self) -> &'static str {
        match self.locale {
            Locale::En => "The authenticity of this host cannot be established. Trust its fingerprint to continue?",
            Locale::Cs => "Pravost tohoto hostitele nelze ověřit. Důvěřovat jeho otisku a pokračovat?",
            Locale::De => "Die Authentizität dieses Hosts kann nicht bestätigt werden. Fingerabdruck vertrauen und fortfahren?",
            Locale::Es => "No se puede confirmar la autenticidad de este host. ¿Confiar en su huella para continuar?",
            Locale::Fr => "L'authenticité de cet hôte ne peut pas être établie. Faire confiance à son empreinte pour continuer ?",
            Locale::It => "L'autenticità di questo host non può essere verificata. Fidarsi della sua impronta per continuare?",
            Locale::Pl => "Nie można potwierdzić autentyczności tego hosta. Czy zaufać jego odciskowi i kontynuować?",
            Locale::Pt => "A autenticidade deste host não pode ser confirmada. Confiar na impressão digital para continuar?",
            Locale::Zh => "无法确认此主机的真实性。是否信任其指纹并继续连接？",
            Locale::Ja => "このホストの真正性を確認できません。フィンガープリントを信頼して接続を続けますか？",
        }
    }

    pub fn host_key_changed_warning(&self) -> &'static str {
        match self.locale {
            Locale::En => "WARNING: Remote host identification has changed! This could indicate a man-in-the-middle attack.",
            Locale::Cs => "VAROVÁNÍ: Identifikace vzdáleného hostitele se změnila! Může se jednat o útok typu man-in-the-middle.",
            Locale::De => "WARNUNG: Die Identifikation des Remote-Hosts hat sich geändert! Dies könnte auf einen Man-in-the-Middle-Angriff hinweisen.",
            Locale::Es => "ADVERTENCIA: ¡La identificación del host remoto ha cambiado! Esto podría indicar un ataque de intermediario.",
            Locale::Fr => "ATTENTION : l'identification de l'hôte distant a changé ! Cela peut indiquer une attaque de l'homme du milieu.",
            Locale::It => "ATTENZIONE: l'identificazione dell'host remoto è cambiata! Potrebbe indicare un attacco man-in-the-middle.",
            Locale::Pl => "OSTRZEŻENIE: Identyfikacja zdalnego hosta uległa zmianie! Może to oznaczać atak typu man-in-the-middle.",
            Locale::Pt => "AVISO: A identificação do host remoto mudou! Isso pode indicar um ataque man-in-the-middle.",
            Locale::Zh => "警告：远程主机标识已发生变更！这可能意味着存在中间人攻击。",
            Locale::Ja => "警告：リモートホストの識別情報が変更されました！中間者攻撃の可能性があります。",
        }
    }

    pub fn host_key_trust_and_connect(&self) -> &'static str {
        match self.locale {
            Locale::En => "Trust & Connect",
            Locale::Cs => "Důvěřovat a připojit",
            Locale::De => "Vertrauen & Verbinden",
            Locale::Es => "Confiar y conectar",
            Locale::Fr => "Faire confiance et connecter",
            Locale::It => "Fidati e connetti",
            Locale::Pl => "Zaufaj i połącz",
            Locale::Pt => "Confiar e conectar",
            Locale::Zh => "信任并连接",
            Locale::Ja => "信頼して接続",
        }
    }

    pub fn fingerprint(&self) -> &'static str {
        match self.locale {
            Locale::En => "Fingerprint",
            Locale::Cs => "Otisk (fingerprint)",
            Locale::De => "Fingerabdruck",
            Locale::Es => "Huella digital",
            Locale::Fr => "Empreinte",
            Locale::It => "Impronta digitale",
            Locale::Pl => "Odcisk klucza",
            Locale::Pt => "Impressão digital",
            Locale::Zh => "指纹",
            Locale::Ja => "フィンガープリント",
        }
    }

    // --- v0.5.0: Cloud (S3 / WebDAV) ---
    pub fn s3_region(&self) -> &'static str {
        match self.locale {
            Locale::En => "Region",
            Locale::Cs => "Oblast (Region)",
            Locale::De => "Region",
            Locale::Es => "Región",
            Locale::Fr => "Région",
            Locale::It => "Regione",
            Locale::Pl => "Region",
            Locale::Pt => "Região",
            Locale::Zh => "区域",
            Locale::Ja => "リージョン",
        }
    }

    pub fn s3_bucket(&self) -> &'static str {
        match self.locale {
            Locale::En => "Bucket",
            Locale::Cs => "Bucket",
            Locale::De => "Bucket",
            Locale::Es => "Bucket",
            Locale::Fr => "Bucket",
            Locale::It => "Bucket",
            Locale::Pl => "Bucket",
            Locale::Pt => "Bucket",
            Locale::Zh => "存储桶",
            Locale::Ja => "バケット",
        }
    }

    pub fn s3_path_style(&self) -> &'static str {
        match self.locale {
            Locale::En => "Use Path-Style Addressing",
            Locale::Cs => "Použít adresování ve stylu cesty (Path-Style)",
            Locale::De => "Path-Style-Adressierung verwenden",
            Locale::Es => "Usar direccionamiento de estilo de ruta",
            Locale::Fr => "Utiliser l'adressage de style chemin",
            Locale::It => "Usa indirizzamento path-style",
            Locale::Pl => "Użyj adresowania typu path-style",
            Locale::Pt => "Usar endereçamento path-style",
            Locale::Zh => "使用路径风格寻址 (Path-Style)",
            Locale::Ja => "パススタイルアドレスを使用する",
        }
    }

    // --- v0.5.0: Transfers & Settings ---
    pub fn bandwidth_limit(&self) -> &'static str {
        match self.locale {
            Locale::En => "Bandwidth Limit",
            Locale::Cs => "Limit přenosové rychlosti",
            Locale::De => "Bandbreitenlimit",
            Locale::Es => "Límite de ancho de banda",
            Locale::Fr => "Limite de bande passante",
            Locale::It => "Limite di banda",
            Locale::Pl => "Limit przepustowości",
            Locale::Pt => "Limite de largura de banda",
            Locale::Zh => "带宽限制",
            Locale::Ja => "帯域幅制限",
        }
    }

    pub fn unlimited(&self) -> &'static str {
        match self.locale {
            Locale::En => "Unlimited",
            Locale::Cs => "Neomezeno",
            Locale::De => "Unbegrenzt",
            Locale::Es => "Ilimitado",
            Locale::Fr => "Illimité",
            Locale::It => "Illimitato",
            Locale::Pl => "Bez limitu",
            Locale::Pt => "Ilimitado",
            Locale::Zh => "无限制",
            Locale::Ja => "無制限",
        }
    }

    pub fn notifications_label(&self) -> &'static str {
        match self.locale {
            Locale::En => "Notifications",
            Locale::Cs => "Oznámení",
            Locale::De => "Benachrichtigungen",
            Locale::Es => "Notificaciones",
            Locale::Fr => "Notifications",
            Locale::It => "Notifiche",
            Locale::Pl => "Powiadomienia",
            Locale::Pt => "Notificações",
            Locale::Zh => "通知",
            Locale::Ja => "通知",
        }
    }

    pub fn touch_id_lock_label(&self) -> &'static str {
        match self.locale {
            Locale::En => "Lock with Touch ID",
            Locale::Cs => "Zamknout pomocí Touch ID",
            Locale::De => "Mit Touch ID sperren",
            Locale::Es => "Bloquear con Touch ID",
            Locale::Fr => "Verrouiller avec Touch ID",
            Locale::It => "Blocca con Touch ID",
            Locale::Pl => "Blokuj za pomocą Touch ID",
            Locale::Pt => "Bloquear com Touch ID",
            Locale::Zh => "使用 Touch ID 锁定",
            Locale::Ja => "Touch ID でロック",
        }
    }

    pub fn encrypted_backup(&self) -> &'static str {
        match self.locale {
            Locale::En => "Encrypted Backup",
            Locale::Cs => "Šifrovaná záloha",
            Locale::De => "Verschlüsseltes Backup",
            Locale::Es => "Copia de seguridad cifrada",
            Locale::Fr => "Sauvegarde chiffrée",
            Locale::It => "Backup crittografato",
            Locale::Pl => "Zaszyfrowana kopia zapasowa",
            Locale::Pt => "Backup criptografado",
            Locale::Zh => "加密备份",
            Locale::Ja => "暗号化バックアップ",
        }
    }

    pub fn export_backup(&self) -> &'static str {
        match self.locale {
            Locale::En => "Export Backup",
            Locale::Cs => "Exportovat zálohu",
            Locale::De => "Backup exportieren",
            Locale::Es => "Exportar copia de seguridad",
            Locale::Fr => "Exporter la sauvegarde",
            Locale::It => "Esporta backup",
            Locale::Pl => "Eksportuj kopię zapasową",
            Locale::Pt => "Exportar backup",
            Locale::Zh => "导出备份",
            Locale::Ja => "バックアップをエクスポート",
        }
    }

    pub fn import_backup(&self) -> &'static str {
        match self.locale {
            Locale::En => "Import Backup",
            Locale::Cs => "Importovat zálohu",
            Locale::De => "Backup importieren",
            Locale::Es => "Importar copia de seguridad",
            Locale::Fr => "Importer la sauvegarde",
            Locale::It => "Importa backup",
            Locale::Pl => "Importuj kopię zapasową",
            Locale::Pt => "Importar backup",
            Locale::Zh => "导入备份",
            Locale::Ja => "バックアップをインポート",
        }
    }

    pub fn backup_password(&self) -> &'static str {
        match self.locale {
            Locale::En => "Backup Password",
            Locale::Cs => "Heslo zálohy",
            Locale::De => "Backup-Passwort",
            Locale::Es => "Contraseña de respaldo",
            Locale::Fr => "Mot de passe de sauvegarde",
            Locale::It => "Password di backup",
            Locale::Pl => "Hasło kopii zapasowej",
            Locale::Pt => "Senha do backup",
            Locale::Zh => "备份密码",
            Locale::Ja => "バックアップパスワード",
        }
    }

    pub fn include_passwords(&self) -> &'static str {
        match self.locale {
            Locale::En => "Include Passwords",
            Locale::Cs => "Zahrnout hesla",
            Locale::De => "Passwörter einschließen",
            Locale::Es => "Incluir contraseñas",
            Locale::Fr => "Inclure les mots de passe",
            Locale::It => "Includi password",
            Locale::Pl => "Dołącz hasła",
            Locale::Pt => "Incluir senhas",
            Locale::Zh => "包含密码",
            Locale::Ja => "パスワードを含める",
        }
    }

    pub fn unlock_with_touch_id(&self) -> &'static str {
        match self.locale {
            Locale::En => "Unlock with Touch ID",
            Locale::Cs => "Odemknout pomocí Touch ID",
            Locale::De => "Mit Touch ID entsperren",
            Locale::Es => "Desbloquear con Touch ID",
            Locale::Fr => "Déverrouiller avec Touch ID",
            Locale::It => "Sblocca con Touch ID",
            Locale::Pl => "Odblokuj za pomocą Touch ID",
            Locale::Pt => "Desbloquear com Touch ID",
            Locale::Zh => "使用 Touch ID 解锁",
            Locale::Ja => "Touch ID でロック解除",
        }
    }

    // --- v0.5.0: Self-Update ---
    pub fn download_and_install(&self) -> &'static str {
        match self.locale {
            Locale::En => "Download & Install",
            Locale::Cs => "Stáhnout a nainstalovat",
            Locale::De => "Herunterladen & Installieren",
            Locale::Es => "Descargar e instalar",
            Locale::Fr => "Télécharger et installer",
            Locale::It => "Scarica e installa",
            Locale::Pl => "Pobierz i zainstaluj",
            Locale::Pt => "Baixar e instalar",
            Locale::Zh => "下载并安装",
            Locale::Ja => "ダウンロードしてインストール",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_locale_codes_and_cycle() {
        assert_eq!(Locale::ALL.len(), 10);
        for &loc in Locale::ALL {
            let code = loc.as_code();
            assert_eq!(Locale::from_code(code), loc);
            assert!(!loc.display_name().is_empty());
            assert!(!loc.english_name().is_empty());
            assert!(!loc.flag().is_empty());
        }

        // Test cycle
        assert_eq!(Locale::En.next(), Locale::Cs);
        assert_eq!(Locale::Ja.next(), Locale::En);

        // Unknown code fallback
        assert_eq!(Locale::from_code("unknown"), Locale::En);

        // Test SSH config notice translations
        for &loc in Locale::ALL {
            let t = I18n::new(loc);
            assert!(!t.btn_import_ssh().is_empty());
            assert!(!t.btn_connecting().is_empty());
            assert!(!t.site_connecting_status("example.com", 22).is_empty());
            assert!(!t.notice_ssh_config_not_found().is_empty());
            assert!(!t.notice_ssh_config_no_hosts().is_empty());
            assert!(!t.notice_ssh_config_imported(1).is_empty());
            assert!(!t.notice_ssh_config_imported(3).is_empty());
            assert!(!t.notice_ssh_config_all_exist(2).is_empty());
        }

        // Test transfer error and log i18n
        for &loc in Locale::ALL {
            let t = I18n::new(loc);
            assert!(!t.modal_transfer_error_title().is_empty());
            assert!(!t.transfer_error_question().is_empty());
            assert!(!t.btn_retry().is_empty());
            assert!(!t.btn_skip().is_empty());
            assert!(!t.btn_skip_all().is_empty());
            assert!(!t.btn_abort_transfer().is_empty());
            assert!(!t.btn_show_log().is_empty());
            assert!(!t.btn_hide_log().is_empty());

            // Test Connection Manager redesign i18n
            assert!(!t.modal_site_manager_subtitle().is_empty());
            assert!(!t.placeholder_search_sites().is_empty());
            assert!(!t.btn_new_server().is_empty());
            assert!(!t.tooltip_new_server().is_empty());
            assert!(!t.tooltip_new_folder().is_empty());
            assert!(!t.label_site_folder().is_empty());
            assert!(!t.tooltip_import_ssh().is_empty());
            assert!(!t.tooltip_delete_site().is_empty());
            assert!(!t.label_initial_remote_path().is_empty());
            assert!(!t.label_max_connections_short().is_empty());
            assert!(!t.btn_toggle_show_pass().is_empty());
            assert!(!t.btn_toggle_hide_pass().is_empty());
            assert!(!t.no_matching_sites().is_empty());

            // Test favorites i18n
            assert!(!t.favorites_title().is_empty());
            assert!(!t.favorites_add_current().is_empty());
            assert!(!t.favorites_already_added().is_empty());
            assert!(!t.favorites_empty().is_empty());

            // Test tooltip i18n
            assert!(!t.file_type_label().is_empty());
            assert!(!t.symlink_type_label().is_empty());
            assert!(!t.tooltip_type().is_empty());
            assert!(!t.tooltip_path().is_empty());
            assert!(!t.tooltip_owner().is_empty());
            assert!(!t.tooltip_created().is_empty());
            assert!(!t.act_open_in_terminal().is_empty());

            // Test import & export i18n
            assert!(!t.menu_import_config().is_empty());
            assert!(!t.menu_export_config().is_empty());
            assert!(!t.modal_import_title().is_empty());
            assert!(!t.modal_export_title().is_empty());
            assert!(!t.import_source_label().is_empty());
            assert!(!t.import_source_ruster().is_empty());
            assert!(!t.import_source_winscp().is_empty());
            assert!(!t.import_source_ssh().is_empty());
            assert!(!t.btn_browse().is_empty());
            assert!(!t.btn_import_action().is_empty());
            assert!(!t.btn_export_action().is_empty());
            assert!(!t.import_opt_sites().is_empty());
            assert!(!t.import_opt_passwords().is_empty());
            assert!(!t.import_opt_settings().is_empty());
            assert!(!t.import_opt_favorites().is_empty());
            assert!(!t.export_opt_sites().is_empty());
            assert!(!t.export_opt_passwords().is_empty());
            assert!(!t.export_passwords_warning().is_empty());
            assert!(!t.export_opt_settings().is_empty());
            assert!(!t.export_opt_favorites().is_empty());
            assert!(!t.export_description().is_empty());
        }
    }

    #[test]
    fn test_v050_i18n() {
        for &loc in Locale::ALL {
            let t = I18n::new(loc);
            // Tabs
            assert!(!t.new_tab().is_empty());
            assert!(!t.close_tab().is_empty());
            // File Preview / Quick Look
            assert!(!t.preview_title().is_empty());
            assert!(!t.quick_look().is_empty());
            assert!(!t.preview_truncated().is_empty());
            assert!(!t.preview_loading().is_empty());
            assert!(!t.preview_binary_hint().is_empty());
            // Terminal & Live Tail
            assert!(!t.open_in_terminal().is_empty());
            assert!(!t.live_tail().is_empty());
            assert!(!t.tail_pause().is_empty());
            assert!(!t.tail_resume().is_empty());
            assert!(!t.tail_stop().is_empty());
            assert!(!t.tail_empty().is_empty());
            assert!(!t.tail_follow_file().is_empty());
            // Symlinks
            assert!(!t.create_symlink().is_empty());
            assert!(!t.symlink_target().is_empty());
            assert!(!t.symlink_name().is_empty());
            assert!(!t.follow_symlinks().is_empty());
            // SSH / Security
            assert!(!t.proxy_jump().is_empty());
            assert!(!t.ssh_key_file().is_empty());
            assert!(!t.browse_key().is_empty());
            assert!(!t.ssh_agent_keys().is_empty());
            assert!(!t.key_perm_warning().is_empty());
            assert!(!t.fix_permissions().is_empty());
            assert!(!t.host_key_title().is_empty());
            assert!(!t.host_key_unknown_desc().is_empty());
            assert!(!t.host_key_changed_warning().is_empty());
            assert!(!t.host_key_trust_and_connect().is_empty());
            assert!(!t.fingerprint().is_empty());
            // Cloud (S3 / WebDAV)
            assert!(!t.s3_region().is_empty());
            assert!(!t.s3_bucket().is_empty());
            assert!(!t.s3_path_style().is_empty());
            // Transfers & Settings
            assert!(!t.bandwidth_limit().is_empty());
            assert!(!t.unlimited().is_empty());
            assert!(!t.notifications_label().is_empty());
            assert!(!t.touch_id_lock_label().is_empty());
            assert!(!t.encrypted_backup().is_empty());
            assert!(!t.export_backup().is_empty());
            assert!(!t.import_backup().is_empty());
            assert!(!t.backup_password().is_empty());
            assert!(!t.include_passwords().is_empty());
            assert!(!t.unlock_with_touch_id().is_empty());
            // Self-Update
            assert!(!t.download_and_install().is_empty());
        }
    }
}
