// =============================================================================
// EH3D-ROUTEPRO - src/texts.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! User-visible texts of ROUTEPRO in the eight supported languages.
//! Order: English (default), Spanish, Italian, German, French, Portuguese, Chinese, Japanese.

use eh3d_drillpro::translations;

translations! { Text, tr, ALL_TEXTS;
    MenuLoad => ["~L~oad", "~C~argar", "~C~arica", "~L~aden", "~C~harger", "~C~arregar", "载入(~L~)", "読込(~L~)"],
    MenuPaths => ["~P~aths", "~T~razados", "~P~ercorsi", "P~f~ade", "~T~racés", "T~r~açados", "路径(~P~)", "パス(~P~)"],
    MenuTools => ["~T~ools", "~H~erramientas", "~U~tensili", "~W~erkzeuge", "~O~utils", "~F~erramentas", "刀具(~T~)", "工具(~T~)"],
    MenuConfig => ["~C~onfig.", "C~o~nfig.", "Co~n~fig.", "~K~onfig.", "Co~n~fig.", "Co~n~fig.", "配置(~C~)", "設定(~C~)"],
    MenuStart => ["~S~tart", "~I~niciar", "~A~vvia", "S~t~art", "~D~émarrer", "~I~niciar", "开始(~A~)", "開始(~A~)"],
    MenuLanguage => ["Lan~g~uage", "I~d~ioma", "~L~ingua", "S~p~rache", "~L~angue", "I~d~ioma", "语言(~G~)", "言語(~G~)"],
    MenuQuit => ["~Q~uit", "~S~alir", "~E~sci", "~B~eenden", "~Q~uitter", "~S~air", "退出(~Q~)", "終了(~Q~)"],

    TitleSelectFile => ["Select File", "Seleccionar archivo", "Seleziona file", "Datei wählen", "Choisir un fichier", "Selecionar ficheiro", "选择文件", "ファイル選択"],
    TitlePaths => ["Paths", "Trazados", "Percorsi", "Pfade", "Tracés", "Traçados", "路径", "パス"],
    TitleTools => ["Tool Data", "Datos de herramientas", "Dati utensili", "Werkzeugdaten", "Données d'outils", "Dados das ferramentas", "刀具数据", "工具データ"],
    TitleConfig => ["Configuration", "Configuración", "Configurazione", "Konfiguration", "Configuration", "Configuração", "配置", "設定"],
    TitleLanguage => ["Language", "Idioma", "Lingua", "Sprache", "Langue", "Idioma", "语言", "言語"],
    TitleRouting => ["Routing", "Fresado", "Fresatura", "Fräsen", "Fraisage", "Fresagem", "铣削", "ルーティング"],
    TitleQuit => ["Quit", "Salir", "Esci", "Beenden", "Quitter", "Sair", "退出", "終了"],

    LblFile => ["File", "Archivo", "File", "Datei", "Fichier", "Ficheiro", "文件", "ファイル"],
    LblPaths => ["Paths", "Trazados", "Percorsi", "Pfade", "Tracés", "Traçados", "路径数", "パス数"],
    LblPens => ["Tools", "Herramientas", "Utensili", "Werkzeuge", "Outils", "Ferramentas", "刀具", "工具"],
    LblSize => ["Size (mm)", "Tamaño (mm)", "Dimensioni (mm)", "Größe (mm)", "Taille (mm)", "Tamanho (mm)", "尺寸 (mm)", "サイズ (mm)"],
    LblCut => ["Cut length (mm)", "Longitud de corte (mm)", "Lunghezza di taglio (mm)", "Schnittlänge (mm)", "Longueur de coupe (mm)", "Comprimento de corte (mm)", "切削长度 (mm)", "切削長 (mm)"],
    LblProgress => ["Progress", "Progreso", "Avanzamento", "Fortschritt", "Progression", "Progresso", "进度", "進捗"],
    LblTime => ["Simulated time (s)", "Tiempo simulado (s)", "Tempo simulato (s)", "Simulierte Zeit (s)", "Temps simulé (s)", "Tempo simulado (s)", "模拟时间 (秒)", "シミュレーション時間 (秒)"],
    LblLeft => ["Time left", "Tiempo restante", "Tempo rimasto", "Verbleibende Zeit", "Temps restant", "Tempo restante", "剩余时间", "残り時間"],
    LblSerial => ["Serial interface", "Interfaz serie", "Interfaccia seriale", "Serielle Schnittstelle", "Interface série", "Interface série", "串口", "シリアル"],
    LblIgnored => ["Ignored commands", "Comandos ignorados", "Comandi ignorati", "Ignorierte Befehle", "Commandes ignorées", "Comandos ignorados", "忽略的命令", "無視したコマンド"],

    ColTool => ["Tool", "Herram.", "Utens.", "Werkz.", "Outil", "Ferram.", "刀具", "工具"],
    ColDepth => ["Depth (mm)", "Prof. (mm)", "Prof. (mm)", "Tiefe (mm)", "Prof. (mm)", "Prof. (mm)", "深度 (mm)", "深さ (mm)"],
    ColPasses => ["Passes", "Pasadas", "Passate", "Durchgänge", "Passes", "Passagens", "次数", "回数"],
    ColFeedXY => ["XY feed", "Avance XY", "Avanz. XY", "Vorschub XY", "Avance XY", "Avanço XY", "XY进给", "XY送り"],
    ColFeedZ => ["Z feed", "Avance Z", "Avanz. Z", "Vorschub Z", "Avance Z", "Avanço Z", "Z进给", "Z送り"],
    ColSpindle => ["Spindle", "Husillo", "Mandrino", "Spindel", "Broche", "Fuso", "主轴", "スピンドル"],

    ErrScale => ["The scale must be greater than zero", "La escala debe ser mayor que cero", "La scala deve essere maggiore di zero", "Der Maßstab muss größer als null sein", "L'échelle doit être supérieure à zéro", "A escala tem de ser maior que zero", "缩放比例必须大于零", "倍率は0より大きくしてください"],
    NoTabs => ["An outline gets no tab: that board comes loose when it is cut", "Un contorno queda sin pestañas: esa placa se suelta al cortarla", "Un contorno resta senza linguette: quella scheda si stacca quando viene tagliata", "Ein Umriss bekommt keinen Haltesteg: diese Platine löst sich beim Fräsen", "Un contour n'a aucune attache : cette carte se détache à la découpe", "Um contorno fica sem pontes: essa placa solta-se ao ser cortada", "某个外形没有连接筋：该板切割时会松脱", "タブのない外形があります：その基板は切断時に外れます"],
    NoFile => ["No file loaded", "Ningún archivo cargado", "Nessun file caricato", "Keine Datei geladen", "Aucun fichier chargé", "Nenhum ficheiro carregado", "未载入文件", "ファイル未読込"],
    NoToolFile => ["Tool data file not found", "No se encuentra el archivo de herramientas", "File utensili non trovato", "Werkzeugdatei nicht gefunden", "Fichier d'outils introuvable", "Ficheiro de ferramentas não encontrado", "未找到刀具数据文件", "工具データファイルが見つかりません"],
    ToolDefaults => ["Not in the tool table; cautious values are used for tool", "No está en la tabla de herramientas; se usan valores cautelosos para la herramienta", "Non è nella tabella utensili; si usano valori prudenti per l'utensile", "Nicht in der Werkzeugtabelle; für das Werkzeug gelten vorsichtige Werte", "Absent de la table d'outils ; valeurs prudentes utilisées pour l'outil", "Não está na tabela de ferramentas; usam-se valores prudentes para a ferramenta", "不在刀具表中，该刀具使用保守值：", "工具テーブルにありません。安全側の値を使う工具："],
    LevelServer => ["The height map cannot be used when the job goes through the server", "El mapa de alturas no se puede usar cuando el trabajo pasa por el servidor", "La mappa delle altezze non si può usare quando il lavoro passa dal server", "Die Höhenkarte ist nicht nutzbar, wenn der Auftrag über den Server läuft", "La carte des hauteurs n'est pas utilisable quand le travail passe par le serveur", "O mapa de alturas não pode ser usado quando o trabalho passa pelo servidor", "作业经服务器运行时无法使用高度图", "ジョブがサーバー経由のときは高さマップを使えません"],
    NoConfigFile => ["Configuration file not found", "No se encuentra el archivo de configuración", "File di configurazione non trovato", "Konfigurationsdatei nicht gefunden", "Fichier de configuration introuvable", "Ficheiro de configuração não encontrado", "未找到配置文件", "設定ファイルが見つかりません"],
    ErrRead => ["Error reading plot file", "Error al leer el archivo de trazado", "Errore di lettura del file di tracciato", "Fehler beim Lesen der Plot-Datei", "Erreur de lecture du fichier de tracé", "Erro ao ler o ficheiro de traçado", "读取绘图文件出错", "プロットファイルの読込エラー"],
    ErrCutterFits => ["The cutter cannot follow a path as drawn; the job is not planned", "La fresa no puede seguir un trazado tal como está dibujado; el trabajo no se planifica", "La fresa non può seguire un percorso così com'è disegnato; il lavoro non viene pianificato", "Der Fräser kann einem Pfad so nicht folgen; der Auftrag wird nicht geplant", "La fraise ne peut pas suivre un tracé tel qu'il est dessiné ; le travail n'est pas planifié", "A fresa não pode seguir um percurso tal como está desenhado; o trabalho não é planeado", "铣刀无法按图示走某条路径；作业未规划", "カッターは図面どおりの経路をたどれません。ジョブは計画されません"],
    ErrToolParams => ["Tool settings out of range (passes, depth, feeds or approach); the job is not planned", "Ajustes de herramienta fuera de rango (pasadas, profundidad, avances o aproximación); el trabajo no se planifica", "Impostazioni utensile fuori intervallo (passate, profondità, avanzamenti o avvicinamento); il lavoro non viene pianificato", "Werkzeugeinstellungen außerhalb des Bereichs (Durchgänge, Tiefe, Vorschübe oder Annäherung); der Auftrag wird nicht geplant", "Réglages d'outil hors limites (passes, profondeur, avances ou approche) ; le travail n'est pas planifié", "Definições da ferramenta fora do intervalo (passagens, profundidade, avanços ou aproximação); o trabalho não é planeado", "刀具设置超出范围（次数、深度、进给或接近距离）；作业未规划", "工具の設定が範囲外です（回数、深さ、送り、アプローチ）。ジョブは計画されません"],
    ErrToolRow => ["A value of this tool is not a number; the tool keeps the values it had", "Un valor de esta herramienta no es un número; la herramienta conserva los valores que tenía", "Un valore di questo utensile non è un numero; l'utensile mantiene i valori che aveva", "Ein Wert dieses Werkzeugs ist keine Zahl; das Werkzeug behält seine bisherigen Werte", "Une valeur de cet outil n'est pas un nombre ; l'outil garde les valeurs qu'il avait", "Um valor desta ferramenta não é um número; a ferramenta mantém os valores que tinha", "该刀具的某个值不是数字；刀具保留原有数值", "この工具の値の一つが数値ではありません。工具は元の値のままです"],
    ErrLevelLift => ["The height map asks for more correction of Z than the machine file allows (level_max_lift_mm); the job is not planned", "El mapa de alturas pide más corrección de Z de la que permite el archivo de la máquina (level_max_lift_mm); el trabajo no se planifica", "La mappa delle altezze chiede una correzione di Z maggiore di quella consentita dal file della macchina (level_max_lift_mm); il lavoro non viene pianificato", "Die Höhenkarte verlangt eine größere Z-Korrektur, als die Maschinendatei erlaubt (level_max_lift_mm); der Auftrag wird nicht geplant", "La carte des hauteurs demande une correction de Z supérieure à celle que permet le fichier de la machine (level_max_lift_mm) ; le travail n'est pas planifié", "O mapa de alturas pede mais correção de Z do que o ficheiro da máquina permite (level_max_lift_mm); o trabalho não é planeado", "高度图要求的 Z 修正超过了机器文件允许的范围（level_max_lift_mm）；该作业不会被规划", "高さマップが機械ファイルで許可された量（level_max_lift_mm）を超える Z 補正を要求しています。ジョブは計画されません"],
    ErrLevelTravel => ["The height map raises the board as much as the tool is lifted to travel; the job is not planned", "El mapa de alturas sube la placa tanto como se levanta la herramienta para desplazarse; el trabajo no se planifica", "La mappa delle altezze alza la scheda quanto l'utensile viene sollevato per spostarsi; il lavoro non viene pianificato", "Die Höhenkarte hebt die Platte so weit, wie das Werkzeug zum Verfahren angehoben wird; der Auftrag wird nicht geplant", "La carte des hauteurs relève la carte autant que l'outil est levé pour se déplacer ; le travail n'est pas planifié", "O mapa de alturas sobe a placa tanto quanto a ferramenta é levantada para se deslocar; o trabalho não é planeado", "高度图使电路板升高的量达到了刀具移动时抬起的高度；该作业不会被规划", "高さマップで基板が工具の移動時の持ち上げ量まで高くなります。ジョブは計画されません"],
    OpenNotOffset => ["Open paths cut on the line, without cutter compensation", "Trazados abiertos cortados sobre la línea, sin compensar la fresa", "Percorsi aperti tagliati sulla linea, senza compensazione della fresa", "Offene Pfade auf der Linie gefräst, ohne Fräserkorrektur", "Tracés ouverts coupés sur la ligne, sans compensation de la fraise", "Percursos abertos cortados sobre a linha, sem compensação da fresa", "未闭合路径沿线切割，未做刀具补偿", "開いた経路は工具径補正なしで線上を加工します"],
    ErrLevelUncovered => ["The height map has no height at this point; the job is not planned", "El mapa de alturas no tiene altura en este punto; el trabajo no se planifica", "La mappa delle altezze non ha un'altezza in questo punto; il lavoro non viene pianificato", "Die Höhenkarte hat an diesem Punkt keine Höhe; der Auftrag wird nicht geplant", "La carte des hauteurs n'a pas de hauteur à ce point ; le travail n'est pas planifié", "O mapa de alturas não tem altura neste ponto; o trabalho não é planeado", "高度图在此点没有高度；该作业不会被规划", "高さマップにこの点の高さがありません。ジョブは計画されません"],
    SimOnly => ["SIMULATION - no machine connected", "SIMULACIÓN - sin máquina conectada", "SIMULAZIONE - nessuna macchina collegata", "SIMULATION - keine Maschine verbunden", "SIMULATION - aucune machine connectée", "SIMULAÇÃO - sem máquina ligada", "模拟 - 未连接机器", "シミュレーション - 機械未接続"],
    Uncalibrated => ["Machine not calibrated: motion is simulated only", "Máquina sin calibrar: el movimiento es solo simulado", "Macchina non calibrata: movimento solo simulato", "Maschine nicht kalibriert: Bewegung nur simuliert", "Machine non calibrée : mouvement simulé uniquement", "Máquina não calibrada: movimento apenas simulado", "机器未校准：仅模拟运动", "機械は未校正：動作はシミュレーションのみ"],
    Connecting => ["Connecting control unit ...", "Conectando con la controladora ...", "Connessione all'unità di controllo ...", "Verbinde mit der Steuereinheit ...", "Connexion à l'unité de commande ...", "A ligar à unidade de controlo ...", "正在连接控制器 ...", "コントローラーに接続中 ..."],
    Routing => ["Routing ...", "Fresando ...", "Fresatura ...", "Fräse ...", "Fraisage ...", "A fresar ...", "铣削中 ...", "ルーティング中 ..."],
    Done => ["Done", "Terminado", "Fatto", "Fertig", "Terminé", "Concluído", "完成", "完了"],
    QuitAsk => ["Do you really want to quit?", "¿Seguro que quieres salir?", "Vuoi davvero uscire?", "Wirklich beenden?", "Voulez-vous vraiment quitter ?", "Tem a certeza de que quer sair?", "确定要退出吗？", "本当に終了しますか？"],
    BtnYes => ["Yes", "Sí", "Sì", "Ja", "Oui", "Sim", "是", "はい"],
    BtnNo => ["No", "No", "No", "Nein", "Non", "Não", "否", "いいえ"],
    Directory => ["Directory", "Directorio", "Cartella", "Verzeichnis", "Répertoire", "Pasta", "目录", "フォルダー"],
    StatusMain => [
        "Alt+letter: menu   Esc: back   Enter: accept   Up/Down: move",
        "Alt+letra: menú   Esc: volver   Intro: aceptar   Arriba/Abajo: mover",
        "Alt+lettera: menu   Esc: indietro   Invio: conferma   Su/Giù: muovi",
        "Alt+Buchstabe: Menü   Esc: zurück   Enter: übernehmen   Hoch/Runter: bewegen",
        "Alt+lettre : menu   Échap : retour   Entrée : valider   Haut/Bas : déplacer",
        "Alt+letra: menu   Esc: voltar   Enter: aceitar   Cima/Baixo: mover",
        "Alt+字母：菜单  Esc：返回  回车：确定  上/下：移动",
        "Alt+文字：メニュー  Esc：戻る  Enter：決定  上/下：移動"
    ],

    WaitToolChange => ["Insert tool {} and press Enter", "Inserte la herramienta {} y pulse Intro", "Inserire l'utensile {} e premere Invio", "Werkzeug {} einsetzen und Enter drücken", "Insérez l'outil {} et appuyez sur Entrée", "Insira a ferramenta {} e prima Enter", "请装入刀具 {} 并按回车", "工具 {} を取り付けて Enter を押してください"],
    WaitSpindle => ["Press Enter to start the spindle", "Pulse Intro para arrancar el husillo", "Premere Invio per avviare il mandrino", "Enter drücken, um die Spindel zu starten", "Appuyez sur Entrée pour démarrer la broche", "Prima Enter para arrancar o fuso", "按回车启动主轴", "Enter を押してスピンドルを起動"],
    Stopped => ["Stopped (drivers off)", "Detenido (drivers apagados)", "Fermato (driver spenti)", "Gestoppt (Treiber aus)", "Arrêté (drivers coupés)", "Parado (drivers desligados)", "已停止（驱动器已关闭）", "停止しました（ドライバ off）"],
    LinkFailed => ["Connection failed", "Fallo de conexión", "Connessione fallita", "Verbindung fehlgeschlagen", "Échec de la connexion", "Falha na ligação", "连接失败", "接続に失敗しました"],
    LblLink => ["Link", "Enlace", "Collegamento", "Verbindung", "Liaison", "Ligação", "连接", "接続"],
    LblItems => ["Steps of the job", "Pasos del trabajo", "Passi del lavoro", "Arbeitsschritte", "Étapes du travail", "Passos do trabalho", "作业步骤", "作業ステップ"],
    SpindleLimit => ["Spindle limit:", "Límite del husillo:", "Limite del mandrino:", "Spindelgrenze:", "Limite de la broche :", "Limite do fuso:", "主轴限制：", "スピンドル上限："],
    ChainDropped => ["Server: tool changes not chained", "Servidor: cambios no encadenados", "Server: cambi non concatenati", "Server: Wechsel nicht verkettet", "Serveur : changements non enchaînés", "Servidor: trocas não encadeadas", "服务器：换刀未衔接", "サーバー：工具交換は連結されません"],
    KeyStop => ["Esc: stop", "Esc: detener", "Esc: ferma", "Esc: stoppen", "Échap : arrêter", "Esc: parar", "Esc：停止", "Esc：停止"],
    RealMachine => ["REAL MACHINE ({}) - Start moves it", "MÁQUINA REAL ({}) - Iniciar la mueve", "MACCHINA REALE ({}) - Avvia la muove", "ECHTE MASCHINE ({}) - Start bewegt sie", "MACHINE RÉELLE ({}) - Démarrer la déplace", "MÁQUINA REAL ({}) - Iniciar move-a", "真实机器 ({}) - 开始将使其运动", "実機 ({}) - 開始すると動きます"],
    RealStop => ["Esc stops it; keep a hand near the power switch", "Esc la detiene; ten una mano cerca del interruptor", "Esc la ferma; tieni una mano vicino all'interruttore", "Esc stoppt sie; Hand am Netzschalter halten", "Échap l'arrête ; gardez une main près de l'interrupteur", "Esc pára-a; tenha uma mão perto do interruptor", "Esc 停止；手放在电源开关旁", "Esc で停止；電源スイッチの近くに手を置いてください"],
}
