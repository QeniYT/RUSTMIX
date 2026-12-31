#[repr(usize)]
#[derive(Clone, Copy)]
pub enum T {
    Mixer,
    Settings,
    Inputs,
    Add,
    Remove,
    Device,
    Active,
    Mute,
    Volume,
    Gate,
    Threshold,
    Eq,
    Bass,
    Mid,
    Treble,
    Comp,
    Ratio,
    Makeup,
    Outputs,
    Output,
    Master,
    Start,
    Stop,
    MuteAll,
    Ready,
    Running,
    Stopped,
    AudioError,
    General,
    Audio,
    Hotkeys,
    Language,
    Theme,
    Dark,
    Cyan,
    Olive,
    Light,
    Autostart,
    TrayClose,
    Driver,
    Buffer,
    Rate,
    Save,
    Cancel,
    Reset,
    Channel,
    Off,
    DefaultDevice,
    MasterMute,
    Clear,
    PressKey,
    Conflict,
    Open,
    Exit,
    NoDevice,
    ConfigError,
    Back,
    On,
    Bypass,
    Bind,
    Unavailable,
    Confirm,
    Shared,
    Exclusive,
    Scale,
    MasterSwitch,
    SwitchOff,
    SourceMic,
    SourceLoopback,
    SourceApplication,
    Loopbacks,
    ThemeEditor,
    ColorBackground,
    ColorPanel,
    ColorBorder,
    ColorHighlight,
    ColorWell,
    ColorText,
    ColorDim,
    ColorAccent,
    ColorGreen,
    ColorRed,
    ThemeCode,
    CopyCode,
    PasteCode,
    ImportFile,
    ExportFile,
    CodeReady,
    CodeInvalid,
    ThemeReset,
    Count,
}
const EN:&str="Audio mixer|Settings|Inputs|Add|Remove|Device|Active|Mute|Volume|Gate|Threshold|Equalizer|Bass|Mid|Treble|Compressor|Ratio|Makeup|Outputs|Output|Master|Start|Stop|Mute all|Ready|Mixing|Stopped|Audio error|General|Audio|Hotkeys|Language|Theme|Dark|Cyan|Olive|Light|Start with Windows|Hide on close|Driver|Buffer|Sample rate|Save|Cancel|Reset|Channel|Off|Windows default|Master mute|Clear|Press a key combination|Shortcut unavailable|Open|Exit|No device|Cannot save configuration|Back|On|Bypass|Bind|Unavailable|Confirm|Shared|Exclusive|Scale|Master switch|Off|Microphone|Loopback|Application|Loopback devices|Theme editor|Window background|Panel background|Borders|Edge highlight|Dark surfaces|Main text|Secondary text|Accent color|Activity indicator|Mute red|Theme code & sync|Copy code|Paste code|Import file|Export file|Code ready · 10 colors|Invalid theme code|Reset colors";
const RU:&str="Аудиомикшер|Настройки|Входы|Добавить|Удалить|Устройство|Активен|Заглушить|Громкость|Гейт|Порог|Эквалайзер|Бас|Средние|Высокие|Компрессор|Степень|Усиление|Выходы|Выход|Мастер|Запустить|Остановить|Заглушить всё|Готово|Микширование|Остановлено|Ошибка аудио|Общие|Аудио|Горячие клавиши|Язык|Тема|Тёмная|Циан|Олива|Светлая|Запускать с Windows|Сворачивать при закрытии|Драйвер|Буфер|Частота|Сохранить|Отмена|Сброс|Канал|Выключен|По умолчанию Windows|Без звука: мастер|Очистить|Нажмите сочетание клавиш|Сочетание недоступно|Открыть|Выход|Нет устройства|Не удалось сохранить настройки|Назад|Вкл|Обход|Назначить|Недоступно|Подтвердить|Общий|Эксклюзивный|Шкала|Мастер-выключатель|Выкл|Микрофон|Loopback|Приложение|Выходы Loopback|Редактор темы|Фон окна|Фон панелей|Контуры и границы|Подсветка граней|Тёмные поля|Основной текст|Вторичный текст|Цвет акцента|Индикатор активности|Красный цвет mute|Код темы и обмен|Копировать код|Вставить код|Импорт из файла|Экспорт в файл|Код готов · 10 цветов|Некорректный код темы|Сбросить цвета";
const ES:&str="Mezclador de audio|Ajustes|Entradas|Añadir|Eliminar|Dispositivo|Activo|Silenciar|Volumen|Puerta|Umbral|Ecualizador|Graves|Medios|Agudos|Compresor|Relación|Ganancia|Salidas|Salida|Principal|Iniciar|Detener|Silenciar todo|Listo|Mezclando|Detenido|Error de audio|General|Audio|Atajos|Idioma|Tema|Oscuro|Cian|Oliva|Claro|Iniciar con Windows|Ocultar al cerrar|Controlador|Búfer|Frecuencia|Guardar|Cancelar|Restablecer|Canal|Apagado|Predeterminado de Windows|Silenciar principal|Borrar|Pulse una combinación|Atajo no disponible|Abrir|Salir|Sin dispositivo|No se pudo guardar la configuración|Volver|Sí|Bypass|Asignar|No disponible|Confirmar|Compartido|Exclusivo|Escala|Interruptor principal|Apagado|Micrófono|Loopback|Aplicación|Salidas loopback|Editor de tema|Fondo de ventana|Fondo de paneles|Bordes|Iluminación de bordes|Superficies oscuras|Texto principal|Texto secundario|Color de acento|Indicador de actividad|Rojo de silencio|Código y sincronización|Copiar código|Pegar código|Importar archivo|Exportar archivo|Código listo · 10 colores|Código de tema inválido|Restablecer colores";
const ZH:&str="音频混音器|设置|输入|添加|删除|设备|启用|静音|音量|噪声门|阈值|均衡器|低音|中音|高音|压缩器|压缩比|补偿增益|输出|输出|主音量|启动|停止|全部静音|就绪|混音中|已停止|音频错误|常规|音频|快捷键|语言|主题|深色|青色|橄榄色|浅色|随 Windows 启动|关闭时隐藏|驱动程序|缓冲区|采样率|保存|取消|重置|通道|关闭|Windows 默认|主静音|清除|请按组合键|快捷键不可用|打开|退出|无设备|无法保存配置|返回|开|旁路|绑定|不可用|确认|共享|独占|刻度|主开关|关|麦克风|Loopback|应用程序|Loopback 输出|主题编辑器|窗口背景|面板背景|边框|边缘高光|暗色表面|主文本|次要文本|强调色|活动指示灯|静音红色|主题代码与同步|复制代码|粘贴代码|导入文件|导出文件|代码已就绪 · 10 种颜色|主题代码无效|重置颜色";
const PT:&str="Mixer de áudio|Configurações|Entradas|Adicionar|Remover|Dispositivo|Ativo|Silenciar|Volume|Porta|Limiar|Equalizador|Graves|Médios|Agudos|Compressor|Proporção|Ganho|Saídas|Saída|Principal|Iniciar|Parar|Silenciar tudo|Pronto|Misturando|Parado|Erro de áudio|Geral|Áudio|Atalhos|Idioma|Tema|Escuro|Ciano|Oliva|Claro|Iniciar com Windows|Ocultar ao fechar|Driver|Buffer|Frequência|Salvar|Cancelar|Redefinir|Canal|Desligado|Padrão do Windows|Silenciar principal|Limpar|Pressione uma combinação|Atalho indisponível|Abrir|Sair|Sem dispositivo|Não foi possível salvar|Voltar|Ligado|Bypass|Atribuir|Indisponível|Confirmar|Compartilhado|Exclusivo|Escala|Interruptor principal|Desligado|Microfone|Loopback|Aplicativo|Saídas loopback|Editor de tema|Fundo da janela|Fundo dos painéis|Bordas|Realce das bordas|Superfícies escuras|Texto principal|Texto secundário|Cor de destaque|Indicador de atividade|Vermelho do mudo|Código e sincronização|Copiar código|Colar código|Importar arquivo|Exportar arquivo|Código pronto · 10 cores|Código de tema inválido|Redefinir cores";
const DE:&str="Audiomixer|Einstellungen|Eingänge|Hinzufügen|Entfernen|Gerät|Aktiv|Stumm|Lautstärke|Gate|Schwelle|Equalizer|Bass|Mitten|Höhen|Kompressor|Verhältnis|Verstärkung|Ausgänge|Ausgang|Master|Starten|Stoppen|Alles stumm|Bereit|Mischt|Gestoppt|Audiofehler|Allgemein|Audio|Tastenkürzel|Sprache|Design|Dunkel|Cyan|Oliv|Hell|Mit Windows starten|Beim Schließen ausblenden|Treiber|Puffer|Abtastrate|Speichern|Abbrechen|Zurücksetzen|Kanal|Aus|Windows-Standard|Master stumm|Löschen|Tastenkombination drücken|Kürzel nicht verfügbar|Öffnen|Beenden|Kein Gerät|Konfiguration nicht gespeichert|Zurück|Ein|Bypass|Belegen|Nicht verfügbar|Bestätigen|Gemeinsam|Exklusiv|Skala|Hauptschalter|Aus|Mikrofon|Loopback|Anwendung|Loopback-Ausgänge|Theme-Editor|Fensterhintergrund|Panelhintergrund|Rahmen|Kantenlicht|Dunkle Flächen|Haupttext|Sekundärtext|Akzentfarbe|Aktivitätsanzeige|Mute-Rot|Theme-Code und Abgleich|Code kopieren|Code einfügen|Datei importieren|Datei exportieren|Code bereit · 10 Farben|Ungültiger Theme-Code|Farben zurücksetzen";
const JA:&str="オーディオミキサー|設定|入力|追加|削除|デバイス|有効|ミュート|音量|ゲート|しきい値|イコライザー|低音|中音|高音|コンプレッサー|比率|補正ゲイン|出力|出力|マスター|開始|停止|すべてミュート|準備完了|ミキシング中|停止中|音声エラー|一般|音声|ショートカット|言語|テーマ|ダーク|シアン|オリーブ|ライト|Windows 起動時に開始|閉じると非表示|ドライバー|バッファー|サンプルレート|保存|キャンセル|リセット|チャンネル|オフ|Windows の既定|マスターミュート|解除|キーを押してください|使用できないキーです|開く|終了|デバイスなし|設定を保存できません|戻る|オン|バイパス|割り当て|使用不可|確認|共有|排他|目盛り|マスタースイッチ|オフ|マイク|Loopback|アプリ|Loopback 出力|テーマ編集|ウィンドウ背景|パネル背景|境界線|縁のハイライト|暗い面|メイン文字|補助文字|アクセント色|動作インジケーター|ミュートの赤|テーマコードと同期|コードをコピー|コードを貼り付け|ファイルをインポート|ファイルへエクスポート|コード準備完了 · 10 色|テーマコードが無効|色をリセット";
const KO:&str="오디오 믹서|설정|입력|추가|삭제|장치|활성|음소거|볼륨|게이트|임계값|이퀄라이저|저음|중음|고음|컴프레서|비율|보상 게인|출력|출력|마스터|시작|정지|모두 음소거|준비|믹싱 중|정지됨|오디오 오류|일반|오디오|단축키|언어|테마|어두움|시안|올리브|밝음|Windows와 함께 시작|닫을 때 숨기기|드라이버|버퍼|샘플링 주파수|저장|취소|초기화|채널|꺼짐|Windows 기본값|마스터 음소거|지우기|키 조합을 누르세요|단축키 사용 불가|열기|종료|장치 없음|설정 저장 실패|뒤로|켜짐|바이패스|지정|사용 불가|확인|공유|독점|눈금|마스터 스위치|끔|마이크|Loopback|앱|Loopback 출력|테마 편집기|창 배경|패널 배경|테두리|가장자리 강조|어두운 표면|기본 텍스트|보조 텍스트|강조 색상|활동 표시등|음소거 빨강|테마 코드 동기화|코드 복사|코드 붙여넣기|파일 가져오기|파일 내보내기|코드 준비 완료 · 10색|잘못된 테마 코드|색상 초기화";
const HI:&str="ऑडियो मिक्सर|सेटिंग्स|इनपुट|जोड़ें|हटाएँ|डिवाइस|सक्रिय|म्यूट|वॉल्यूम|गेट|सीमा|इक्वलाइज़र|बास|मध्य|ट्रेबल|कंप्रेसर|अनुपात|मेकअप गेन|आउटपुट|आउटपुट|मास्टर|शुरू करें|रोकें|सब म्यूट करें|तैयार|मिक्स हो रहा है|रुका हुआ|ऑडियो त्रुटि|सामान्य|ऑडियो|शॉर्टकट|भाषा|थीम|गहरा|सियान|जैतूनी|हल्का|Windows के साथ शुरू करें|बंद करने पर छिपाएँ|ड्राइवर|बफ़र|सैंपल दर|सहेजें|रद्द करें|रीसेट|चैनल|बंद|Windows डिफ़ॉल्ट|मास्टर म्यूट|साफ़ करें|कुंजी संयोजन दबाएँ|शॉर्टकट उपलब्ध नहीं|खोलें|बाहर निकलें|कोई डिवाइस नहीं|सेटिंग्स सहेजी नहीं गईं|वापस|चालू|बायपास|निर्धारित करें|अनुपलब्ध|पुष्टि करें|साझा|अनन्य|स्केल|मास्टर स्विच|बंद|माइक्रोफ़ोन|Loopback|ऐप|Loopback आउटपुट|थीम संपादक|विंडो पृष्ठभूमि|पैनल पृष्ठभूमि|सीमाएँ|किनारा हाइलाइट|गहरे सतह|मुख्य पाठ|द्वितीयक पाठ|एक्सेंट रंग|गतिविधि संकेतक|म्यूट लाल|थीम कोड सिंक|कोड कॉपी करें|कोड पेस्ट करें|फ़ाइल आयात करें|फ़ाइल निर्यात करें|कोड तैयार · 10 रंग|अमान्य थीम कोड|रंग रीसेट करें";
const ID:&str="Pencampur audio|Pengaturan|Masukan|Tambah|Hapus|Perangkat|Aktif|Bisukan|Volume|Gerbang|Ambang|Ekualiser|Bas|Tengah|Trebel|Kompresor|Rasio|Penguatan|Keluaran|Keluaran|Master|Mulai|Berhenti|Bisukan semua|Siap|Sedang mencampur|Berhenti|Kesalahan audio|Umum|Audio|Pintasan|Bahasa|Tema|Gelap|Sian|Zaitun|Terang|Mulai bersama Windows|Sembunyikan saat ditutup|Driver|Buffer|Laju sampel|Simpan|Batal|Atur ulang|Kanal|Mati|Bawaan Windows|Bisukan master|Hapus|Tekan kombinasi tombol|Pintasan tidak tersedia|Buka|Keluar|Tanpa perangkat|Konfigurasi gagal disimpan|Kembali|Nyala|Lewati|Atur|Tidak tersedia|Konfirmasi|Bersama|Eksklusif|Skala|Sakelar master|Mati|Mikrofon|Loopback|Aplikasi|Keluaran loopback|Editor tema|Latar jendela|Latar panel|Batas|Sorotan tepi|Permukaan gelap|Teks utama|Teks sekunder|Warna aksen|Indikator aktivitas|Merah bisu|Kode dan sinkronisasi tema|Salin kode|Tempel kode|Impor file|Ekspor file|Kode siap · 10 warna|Kode tema tidak valid|Atur ulang warna";
const FR:&str="Mélangeur audio|Paramètres|Entrées|Ajouter|Supprimer|Périphérique|Actif|Muet|Volume|Porte de bruit|Seuil|Égaliseur|Graves|Médiums|Aigus|Compresseur|Ratio|Gain de sortie|Sorties|Sortie|Master|Démarrer|Arrêter|Tout couper|Prêt|Mixage en cours|Arrêté|Erreur audio|Général|Audio|Raccourcis clavier|Langue|Thème|Sombre|Cyan|Olive|Clair|Lancer avec Windows|Masquer à la fermeture|Pilote|Tampon|Fréquence d’échantillonnage|Enregistrer|Annuler|Réinitialiser|Canal|Désactivé|Par défaut Windows|Couper le master|Effacer|Appuyez sur une combinaison de touches|Raccourci indisponible|Ouvrir|Quitter|Aucun périphérique|Impossible d’enregistrer la configuration|Retour|Activé|Contourner|Associer|Indisponible|Confirmer|Partagé|Exclusif|Échelle|Interrupteur principal|Désactivé|Microphone|Loopback|Application|Périphériques loopback|Éditeur de thème|Fond de fenêtre|Fond des panneaux|Bordures|Éclairage des bords|Surfaces sombres|Texte principal|Texte secondaire|Couleur d’accentuation|Indicateur d’activité|Rouge muet|Code et synchronisation du thème|Copier le code|Coller le code|Importer un fichier|Exporter un fichier|Code prêt · 10 couleurs|Code de thème invalide|Réinitialiser les couleurs";
const PL:&str="Mikser audio|Ustawienia|Wejścia|Dodaj|Usuń|Urządzenie|Aktywny|Wycisz|Głośność|Bramka szumów|Próg|Korektor|Bas|Średnie|Wysokie|Kompresor|Proporcja|Wzmocnienie|Wyjścia|Wyjście|Główne|Uruchom|Zatrzymaj|Wycisz wszystko|Gotowe|Miksowanie|Zatrzymano|Błąd audio|Ogólne|Dźwięk|Skróty klawiszowe|Język|Motyw|Ciemny|Cyjan|Oliwkowy|Jasny|Uruchamiaj z Windows|Ukrywaj po zamknięciu|Sterownik|Bufor|Częstotliwość próbkowania|Zapisz|Anuluj|Resetuj|Kanał|Wyłączone|Domyślne Windows|Wycisz główne|Wyczyść|Naciśnij kombinację klawiszy|Skrót niedostępny|Otwórz|Zamknij|Brak urządzenia|Nie można zapisać konfiguracji|Wstecz|Włączone|Pomiń|Przypisz|Niedostępne|Potwierdź|Współdzielony|Wyłączny|Skala|Przełącznik główny|Wyłączone|Mikrofon|Loopback|Aplikacja|Urządzenia loopback|Edytor motywu|Tło okna|Tło paneli|Obramowania|Podświetlenie krawędzi|Ciemne powierzchnie|Tekst główny|Tekst dodatkowy|Kolor akcentu|Wskaźnik aktywności|Czerwień wyciszenia|Kod motywu i synchronizacja|Kopiuj kod|Wklej kod|Importuj plik|Eksportuj plik|Kod gotowy · 10 kolorów|Nieprawidłowy kod motywu|Resetuj kolory";
const ZHT:&str="音訊混音器|設定|輸入|新增|移除|裝置|啟用|靜音|音量|噪音閘|門檻|等化器|低音|中音|高音|壓縮器|壓縮比|補償增益|輸出|輸出|主音量|啟動|停止|全部靜音|就緒|混音中|已停止|音訊錯誤|一般|音訊|快速鍵|語言|主題|深色|青色|橄欖綠|淺色|隨 Windows 啟動|關閉時隱藏|驅動程式|緩衝區|取樣率|儲存|取消|重設|聲道|關閉|Windows 預設|主音量靜音|清除|請按下按鍵組合|快速鍵無法使用|開啟|結束|沒有裝置|無法儲存設定|返回|開啟|旁通|指定|無法使用|確認|共享|獨佔|刻度|主開關|關閉|麥克風|Loopback|應用程式|Loopback 裝置|主題編輯器|視窗背景|面板背景|邊框|邊緣亮光|深色表面|主要文字|次要文字|強調色|活動指示器|靜音紅色|主題代碼與同步|複製代碼|貼上代碼|匯入檔案|匯出檔案|代碼就緒 · 10 種顏色|主題代碼無效|重設顏色";
const TR:&str="Ses mikseri|Ayarlar|Girişler|Ekle|Kaldır|Aygıt|Etkin|Sesi kapat|Ses düzeyi|Gürültü kapısı|Eşik|Ekolayzır|Bas|Orta|Tiz|Kompresör|Oran|Kazanç|Çıkışlar|Çıkış|Ana ses|Başlat|Durdur|Tümünü sustur|Hazır|Karıştırılıyor|Durduruldu|Ses hatası|Genel|Ses|Kısayollar|Dil|Tema|Koyu|Camgöbeği|Zeytin|Açık|Windows ile başlat|Kapatınca gizle|Sürücü|Arabellek|Örnekleme hızı|Kaydet|İptal|Sıfırla|Kanal|Kapalı|Windows varsayılanı|Ana sesi sustur|Temizle|Bir tuş birleşimine basın|Kısayol kullanılamıyor|Aç|Çıkış|Aygıt yok|Yapılandırma kaydedilemedi|Geri|Açık|Atla|Ata|Kullanılamıyor|Onayla|Paylaşımlı|Özel|Ölçek|Ana anahtar|Kapalı|Mikrofon|Loopback|Uygulama|Loopback aygıtları|Tema düzenleyici|Pencere arka planı|Panel arka planı|Kenarlıklar|Kenar vurgusu|Koyu yüzeyler|Ana metin|İkincil metin|Vurgu rengi|Etkinlik göstergesi|Sessiz kırmızısı|Tema kodu ve eşitleme|Kodu kopyala|Kodu yapıştır|Dosyadan içe aktar|Dosyaya aktar|Kod hazır · 10 renk|Geçersiz tema kodu|Renkleri sıfırla";
const AR:&str="مكسر الصوت|الإعدادات|المدخلات|إضافة|إزالة|الجهاز|نشط|كتم|مستوى الصوت|بوابة الضجيج|العتبة|معادل الصوت|الجهير|المتوسط|الحاد|ضاغط الصوت|النسبة|الكسب|المخرجات|المخرج|الرئيسي|تشغيل|إيقاف|كتم الكل|جاهز|قيد المزج|متوقف|خطأ صوتي|عام|الصوت|اختصارات|اللغة|السمة|داكن|سماوي|زيتوني|فاتح|التشغيل مع Windows|إخفاء عند الإغلاق|برنامج التشغيل|المخزن المؤقت|معدل العينة|حفظ|إلغاء|إعادة ضبط|القناة|إيقاف|افتراضي Windows|كتم الرئيسي|مسح|اضغط مجموعة مفاتيح|الاختصار غير متاح|فتح|خروج|لا يوجد جهاز|تعذر حفظ الإعدادات|رجوع|تشغيل|تجاوز|تعيين|غير متاح|تأكيد|مشترك|حصري|المقياس|مفتاح الرئيسي|إيقاف|ميكروفون|Loopback|تطبيق|أجهزة Loopback|محرر السمة|خلفية النافذة|خلفية اللوحات|الحدود|إضاءة الحواف|الأسطح الداكنة|النص الرئيسي|النص الثانوي|لون التمييز|مؤشر النشاط|أحمر الكتم|رمز السمة والمزامنة|نسخ الرمز|لصق الرمز|استيراد ملف|تصدير ملف|الرمز جاهز · 10 ألوان|رمز السمة غير صالح|إعادة ضبط الألوان";
const TH:&str="มิกเซอร์เสียง|การตั้งค่า|อินพุต|เพิ่ม|ลบ|อุปกรณ์|ทำงาน|ปิดเสียง|ระดับเสียง|เกต|ค่าเกณฑ์|อีควอไลเซอร์|เสียงทุ้ม|เสียงกลาง|เสียงแหลม|คอมเพรสเซอร์|อัตราส่วน|เกนชดเชย|เอาต์พุต|เอาต์พุต|มาสเตอร์|เริ่ม|หยุด|ปิดเสียงทั้งหมด|พร้อม|กำลังมิกซ์|หยุดแล้ว|ข้อผิดพลาดเสียง|ทั่วไป|เสียง|ปุ่มลัด|ภาษา|ธีม|มืด|ไซแอน|เขียวมะกอก|สว่าง|เริ่มพร้อม Windows|ซ่อนเมื่อปิด|ไดรเวอร์|บัฟเฟอร์|อัตราการสุ่มตัวอย่าง|บันทึก|ยกเลิก|รีเซ็ต|แชนเนล|ปิด|ค่าเริ่มต้น Windows|ปิดเสียงมาสเตอร์|ล้าง|กดชุดคีย์ลัด|ปุ่มลัดไม่พร้อมใช้|เปิด|ออก|ไม่มีอุปกรณ์|บันทึกการตั้งค่าไม่ได้|ย้อนกลับ|เปิด|บายพาส|กำหนด|ไม่พร้อมใช้|ยืนยัน|ใช้ร่วมกัน|เฉพาะ|สเกล|สวิตช์มาสเตอร์|ปิด|ไมโครโฟน|Loopback|แอปพลิเคชัน|อุปกรณ์ Loopback|แก้ไขธีม|พื้นหลังหน้าต่าง|พื้นหลังแผง|เส้นขอบ|ไฮไลต์ขอบ|พื้นผิวสีเข้ม|ข้อความหลัก|ข้อความรอง|สีเน้น|ตัวบ่งชี้กิจกรรม|สีแดงปิดเสียง|รหัสธีมและการซิงค์|คัดลอกรหัส|วางรหัส|นำเข้าไฟล์|ส่งออกไฟล์|รหัสพร้อม · 10 สี|รหัสธีมไม่ถูกต้อง|รีเซ็ตสี";
const UK:&str="Аудіомікшер|Налаштування|Входи|Додати|Видалити|Пристрій|Активний|Вимкнути звук|Гучність|Шумовий гейт|Поріг|Еквалайзер|Бас|Середні|Високі|Компресор|Співвідношення|Підсилення|Виходи|Вихід|Майстер|Запустити|Зупинити|Вимкнути все|Готово|Мікшування|Зупинено|Помилка аудіо|Загальні|Аудіо|Гарячі клавіші|Мова|Тема|Темна|Ціан|Оливкова|Світла|Запускати з Windows|Згортати під час закриття|Драйвер|Буфер|Частота дискретизації|Зберегти|Скасувати|Скинути|Канал|Вимкнено|За замовчуванням Windows|Вимкнути майстер|Очистити|Натисніть комбінацію клавіш|Комбінація недоступна|Відкрити|Вийти|Немає пристрою|Не вдалося зберегти налаштування|Назад|Увімкнено|Обхід|Призначити|Недоступно|Підтвердити|Спільний|Ексклюзивний|Шкала|Головний перемикач|Вимкнено|Мікрофон|Loopback|Застосунок|Пристрої Loopback|Редактор теми|Тло вікна|Тло панелей|Межі|Підсвічування країв|Темні поверхні|Основний текст|Додатковий текст|Колір акценту|Індикатор активності|Червоний вимкнення звуку|Код теми й синхронізація|Копіювати код|Вставити код|Імпорт файлу|Експорт файлу|Код готовий · 10 кольорів|Некоректний код теми|Скинути кольори";
const IT:&str="Mixer audio|Impostazioni|Ingressi|Aggiungi|Rimuovi|Dispositivo|Attivo|Disattiva audio|Volume|Gate|Soglia|Equalizzatore|Bassi|Medi|Alti|Compressore|Rapporto|Guadagno|Uscite|Uscita|Master|Avvia|Arresta|Disattiva tutto|Pronto|Mix in corso|Arrestato|Errore audio|Generale|Audio|Scorciatoie|Lingua|Tema|Scuro|Ciano|Oliva|Chiaro|Avvia con Windows|Nascondi alla chiusura|Driver|Buffer|Frequenza di campionamento|Salva|Annulla|Reimposta|Canale|Disattivato|Predefinito Windows|Disattiva master|Cancella|Premi una combinazione di tasti|Scorciatoia non disponibile|Apri|Esci|Nessun dispositivo|Impossibile salvare la configurazione|Indietro|Attivo|Bypass|Assegna|Non disponibile|Conferma|Condiviso|Esclusivo|Scala|Interruttore master|Disattivato|Microfono|Loopback|Applicazione|Dispositivi loopback|Editor tema|Sfondo finestra|Sfondo pannelli|Bordi|Evidenziazione bordi|Superfici scure|Testo principale|Testo secondario|Colore accento|Indicatore attività|Rosso silenziamento|Codice tema e sincronizzazione|Copia codice|Incolla codice|Importa file|Esporta file|Codice pronto · 10 colori|Codice tema non valido|Reimposta colori";
const CS:&str="Zvukový mixér|Nastavení|Vstupy|Přidat|Odebrat|Zařízení|Aktivní|Ztlumit|Hlasitost|Šumová brána|Práh|Ekvalizér|Basy|Středy|Výšky|Kompresor|Poměr|Zesílení|Výstupy|Výstup|Hlavní|Spustit|Zastavit|Ztlumit vše|Připraveno|Míchání|Zastaveno|Chyba zvuku|Obecné|Zvuk|Klávesové zkratky|Jazyk|Motiv|Tmavý|Azurový|Olivový|Světlý|Spouštět s Windows|Při zavření skrýt|Ovladač|Vyrovnávací paměť|Vzorkovací frekvence|Uložit|Zrušit|Obnovit|Kanál|Vypnuto|Výchozí Windows|Ztlumit hlavní|Vymazat|Stiskněte kombinaci kláves|Zkratka není dostupná|Otevřít|Ukončit|Žádné zařízení|Konfiguraci nelze uložit|Zpět|Zapnuto|Obejít|Přiřadit|Nedostupné|Potvrdit|Sdílený|Výhradní|Měřítko|Hlavní přepínač|Vypnuto|Mikrofon|Loopback|Aplikace|Zařízení loopback|Editor motivu|Pozadí okna|Pozadí panelů|Okraje|Zvýraznění okrajů|Tmavé plochy|Hlavní text|Vedlejší text|Barva zvýraznění|Indikátor aktivity|Červená při ztlumení|Kód motivu a synchronizace|Kopírovat kód|Vložit kód|Importovat soubor|Exportovat soubor|Kód připraven · 10 barev|Neplatný kód motivu|Obnovit barvy";
const VI:&str="Bộ trộn âm thanh|Cài đặt|Đầu vào|Thêm|Xóa|Thiết bị|Đang bật|Tắt tiếng|Âm lượng|Cổng tiếng ồn|Ngưỡng|Bộ cân bằng|Âm trầm|Âm trung|Âm cao|Bộ nén|Tỷ lệ|Bù khuếch đại|Đầu ra|Đầu ra|Tổng|Bắt đầu|Dừng|Tắt tiếng tất cả|Sẵn sàng|Đang trộn|Đã dừng|Lỗi âm thanh|Chung|Âm thanh|Phím tắt|Ngôn ngữ|Giao diện|Tối|Lục lam|Ô liu|Sáng|Khởi động cùng Windows|Ẩn khi đóng|Trình điều khiển|Bộ đệm|Tần số lấy mẫu|Lưu|Hủy|Đặt lại|Kênh|Tắt|Mặc định Windows|Tắt tiếng tổng|Xóa|Nhấn tổ hợp phím|Phím tắt không khả dụng|Mở|Thoát|Không có thiết bị|Không thể lưu cấu hình|Quay lại|Bật|Bỏ qua|Gán|Không khả dụng|Xác nhận|Dùng chung|Độc quyền|Tỷ lệ|Công tắc tổng|Tắt|Micrô|Loopback|Ứng dụng|Thiết bị loopback|Trình chỉnh sửa giao diện|Nền cửa sổ|Nền bảng|Đường viền|Tô sáng cạnh|Bề mặt tối|Văn bản chính|Văn bản phụ|Màu nhấn|Chỉ báo hoạt động|Màu đỏ tắt tiếng|Mã giao diện và đồng bộ|Sao chép mã|Dán mã|Nhập tệp|Xuất tệp|Mã sẵn sàng · 10 màu|Mã giao diện không hợp lệ|Đặt lại màu";
const NL:&str="Audiomixer|Instellingen|Ingangen|Toevoegen|Verwijderen|Apparaat|Actief|Dempen|Volume|Ruispoort|Drempel|Equalizer|Lage tonen|Middentonen|Hoge tonen|Compressor|Verhouding|Versterking|Uitgangen|Uitgang|Master|Starten|Stoppen|Alles dempen|Gereed|Mixen|Gestopt|Audiofout|Algemeen|Audio|Sneltoetsen|Taal|Thema|Donker|Cyaan|Olijf|Licht|Starten met Windows|Verbergen bij sluiten|Stuurprogramma|Buffer|Samplefrequentie|Opslaan|Annuleren|Resetten|Kanaal|Uit|Windows-standaard|Master dempen|Wissen|Druk een toetscombinatie|Sneltoets niet beschikbaar|Openen|Afsluiten|Geen apparaat|Configuratie opslaan mislukt|Terug|Aan|Omzeilen|Toewijzen|Niet beschikbaar|Bevestigen|Gedeeld|Exclusief|Schaal|Masterknop|Uit|Microfoon|Loopback|Applicatie|Loopbackapparaten|Thema-editor|Vensterachtergrond|Paneelachtergrond|Randen|Randaccent|Donkere vlakken|Hoofdtekst|Secundaire tekst|Accentkleur|Activiteitsindicator|Demprood|Themacode en synchronisatie|Code kopiëren|Code plakken|Bestand importeren|Bestand exporteren|Code gereed · 10 kleuren|Ongeldige themacode|Kleuren resetten";
const HU:&str="Hangkeverő|Beállítások|Bemenetek|Hozzáadás|Eltávolítás|Eszköz|Aktív|Némítás|Hangerő|Zajkapu|Küszöb|Hangszínszabályzó|Mély|Közép|Magas|Kompresszor|Arány|Kimeneti erősítés|Kimenetek|Kimenet|Fő|Indítás|Leállítás|Összes némítása|Kész|Keverés|Leállítva|Hanghiba|Általános|Hang|Gyorsbillentyűk|Nyelv|Téma|Sötét|Cián|Olíva|Világos|Indítás a Windowszal|Elrejtés bezáráskor|Illesztőprogram|Puffer|Mintavételi frekvencia|Mentés|Mégse|Visszaállítás|Csatorna|Kikapcsolva|Windows alapértelmezett|Fő némítása|Törlés|Nyomja meg a billentyűkombinációt|A gyorsbillentyű nem érhető el|Megnyitás|Kilépés|Nincs eszköz|A beállítás nem menthető|Vissza|Bekapcsolva|Megkerülés|Hozzárendelés|Nem érhető el|Megerősítés|Megosztott|Kizárólagos|Skála|Főkapcsoló|Kikapcsolva|Mikrofon|Loopback|Alkalmazás|Loopback eszközök|Témaszerkesztő|Ablak háttere|Panelek háttere|Szegélyek|Élszínezés|Sötét felületek|Fő szöveg|Másodlagos szöveg|Kiemelőszín|Aktivitásjelző|Némítás piros|Témakód és szinkronizálás|Kód másolása|Kód beillesztése|Fájl importálása|Fájl exportálása|Kód kész · 10 szín|Érvénytelen témakód|Színek visszaállítása";
const SV:&str="Ljudmixer|Inställningar|Ingångar|Lägg till|Ta bort|Enhet|Aktiv|Ljud av|Volym|Brusgrind|Tröskel|Equalizer|Bas|Mellanregister|Diskant|Kompressor|Förhållande|Förstärkning|Utgångar|Utgång|Master|Starta|Stoppa|Stäng av allt ljud|Klar|Mixar|Stoppad|Ljudfel|Allmänt|Ljud|Kortkommandon|Språk|Tema|Mörkt|Cyan|Oliv|Ljust|Starta med Windows|Dölj vid stängning|Drivrutin|Buffert|Samplingsfrekvens|Spara|Avbryt|Återställ|Kanal|Av|Windows-standard|Stäng av masterljud|Rensa|Tryck en tangentkombination|Kortkommandot är inte tillgängligt|Öppna|Avsluta|Ingen enhet|Det gick inte att spara konfigurationen|Tillbaka|På|Förbikoppla|Tilldela|Inte tillgängligt|Bekräfta|Delad|Exklusiv|Skala|Masterbrytare|Av|Mikrofon|Loopback|Program|Loopback-enheter|Temaredigerare|Fönsterbakgrund|Panelbakgrund|Kanter|Kantmarkering|Mörka ytor|Huvudtext|Sekundär text|Accentfärg|Aktivitetsindikator|Ljud av-röd|Temakod och synkronisering|Kopiera kod|Klistra in kod|Importera fil|Exportera fil|Kod klar · 10 färger|Ogiltig temakod|Återställ färger";
const RO:&str="Mixer audio|Setări|Intrări|Adaugă|Elimină|Dispozitiv|Activ|Dezactivează sunetul|Volum|Poartă de zgomot|Prag|Egalizator|Bași|Medii|Înalte|Compresor|Raport|Amplificare|Ieșiri|Ieșire|Principal|Pornește|Oprește|Dezactivează tot|Gata|Se mixează|Oprit|Eroare audio|General|Audio|Scurtături|Limbă|Temă|Întunecată|Cian|Măsliniu|Deschisă|Pornește cu Windows|Ascunde la închidere|Driver|Buffer|Frecvență de eșantionare|Salvează|Anulează|Resetează|Canal|Oprit|Implicit Windows|Dezactivează principalul|Șterge|Apasă o combinație de taste|Scurtătura nu este disponibilă|Deschide|Ieșire|Niciun dispozitiv|Configurarea nu poate fi salvată|Înapoi|Pornit|Ocolește|Atribuie|Indisponibil|Confirmă|Partajat|Exclusiv|Scară|Comutator principal|Oprit|Microfon|Loopback|Aplicație|Dispozitive loopback|Editor de teme|Fundal fereastră|Fundal panouri|Contururi|Evidențiere margini|Suprafețe întunecate|Text principal|Text secundar|Culoare accent|Indicator activitate|Roșu pentru mut|Cod temă și sincronizare|Copiază codul|Lipește codul|Importă fișier|Exportă fișier|Cod gata · 10 culori|Cod de temă invalid|Resetează culorile";
const FI:&str="Äänimikseri|Asetukset|Sisääntulot|Lisää|Poista|Laite|Aktiivinen|Mykistä|Äänenvoimakkuus|Kohinasalpa|Kynnys|Taajuuskorjain|Basso|Keskialue|Diskantti|Kompressori|Suhde|Lisävahvistus|Ulostulot|Ulostulo|Pää|Käynnistä|Pysäytä|Mykistä kaikki|Valmis|Miksataan|Pysäytetty|Äänivirhe|Yleiset|Ääni|Pikanäppäimet|Kieli|Teema|Tumma|Syaani|Oliivi|Vaalea|Käynnistä Windowsin kanssa|Piilota suljettaessa|Ajuri|Puskuri|Näytteenottotaajuus|Tallenna|Peruuta|Palauta|Kanava|Pois|Windowsin oletus|Mykistä pääulostulo|Tyhjennä|Paina näppäinyhdistelmää|Pikanäppäin ei ole käytettävissä|Avaa|Lopeta|Ei laitetta|Asetusten tallennus epäonnistui|Takaisin|Päällä|Ohita|Määritä|Ei käytettävissä|Vahvista|Jaettu|Yksinomainen|Asteikko|Pääkytkin|Pois|Mikrofoni|Loopback|Sovellus|Loopback-laitteet|Teemaeditori|Ikkunan tausta|Paneelien tausta|Reunat|Reunakorostus|Tummat pinnat|Pääteksti|Toissijainen teksti|Korostusväri|Toimintailmaisin|Mykistyksen punainen|Teemakoodi ja synkronointi|Kopioi koodi|Liitä koodi|Tuo tiedosto|Vie tiedosto|Koodi valmis · 10 väriä|Virheellinen teemakoodi|Palauta värit";
const DA:&str="Lydmixer|Indstillinger|Indgange|Tilføj|Fjern|Enhed|Aktiv|Slå lyden fra|Lydstyrke|Støjport|Tærskel|Equalizer|Bas|Mellemtoner|Diskant|Kompressor|Forhold|Forstærkning|Udgange|Udgang|Master|Start|Stop|Slå alt fra|Klar|Mikser|Stoppet|Lydfejl|Generelt|Lyd|Genvejstaster|Sprog|Tema|Mørkt|Cyan|Oliven|Lyst|Start med Windows|Skjul ved lukning|Driver|Buffer|Samplerate|Gem|Annuller|Nulstil|Kanal|Fra|Windows-standard|Slå master fra|Ryd|Tryk på en tastekombination|Genvej utilgængelig|Åbn|Afslut|Ingen enhed|Konfigurationen kunne ikke gemmes|Tilbage|Til|Omgå|Tildel|Utilgængelig|Bekræft|Delt|Eksklusiv|Skala|Masterkontakt|Fra|Mikrofon|Loopback|Program|Loopback-enheder|Temaredigering|Vinduesbaggrund|Panelbaggrund|Kanter|Kantfremhævning|Mørke flader|Primær tekst|Sekundær tekst|Accentfarve|Aktivitetsindikator|Mute-rød|Temakode og synkronisering|Kopiér kode|Indsæt kode|Importér fil|Eksportér fil|Kode klar · 10 farver|Ugyldig temakode|Nulstil farver";
const NO:&str="Lydmikser|Innstillinger|Innganger|Legg til|Fjern|Enhet|Aktiv|Demp|Volum|Støyport|Terskel|Equalizer|Bass|Mellomtone|Diskant|Kompressor|Forhold|Forsterkning|Utganger|Utgang|Hoved|Start|Stopp|Demp alle|Klar|Mikser|Stoppet|Lydfeil|Generelt|Lyd|Hurtigtaster|Språk|Tema|Mørk|Cyan|Oliven|Lys|Start med Windows|Skjul ved lukking|Driver|Buffer|Samplingsfrekvens|Lagre|Avbryt|Tilbakestill|Kanal|Av|Windows-standard|Demp hovedlyd|Tøm|Trykk en tastekombinasjon|Hurtigtasten er utilgjengelig|Åpne|Avslutt|Ingen enhet|Kunne ikke lagre konfigurasjonen|Tilbake|På|Omgå|Tildel|Utilgjengelig|Bekreft|Delt|Eksklusiv|Skala|Hovedbryter|Av|Mikrofon|Loopback|Program|Loopback-enheter|Temaredigering|Vindusbakgrunn|Panelbakgrunn|Kanter|Kantutheving|Mørke flater|Hovedtekst|Sekundærtekst|Aksentfarge|Aktivitetsindikator|Dempet rød|Temakode og synkronisering|Kopier kode|Lim inn kode|Importer fil|Eksporter fil|Kode klar · 10 farger|Ugyldig temakode|Tilbakestill farger";
const EL:&str="Μίκτης ήχου|Ρυθμίσεις|Είσοδοι|Προσθήκη|Αφαίρεση|Συσκευή|Ενεργό|Σίγαση|Ένταση|Πύλη θορύβου|Κατώφλι|Ισοσταθμιστής|Μπάσα|Μεσαία|Πρίμα|Συμπιεστής|Αναλογία|Ενίσχυση|Έξοδοι|Έξοδος|Κύρια|Έναρξη|Διακοπή|Σίγαση όλων|Έτοιμο|Γίνεται μίξη|Σταμάτησε|Σφάλμα ήχου|Γενικά|Ήχος|Πλήκτρα συντόμευσης|Γλώσσα|Θέμα|Σκούρο|Κυανό|Λαδί|Ανοιχτό|Εκκίνηση με Windows|Απόκρυψη στο κλείσιμο|Πρόγραμμα οδήγησης|Προσωρινή μνήμη|Ρυθμός δειγματοληψίας|Αποθήκευση|Ακύρωση|Επαναφορά|Κανάλι|Ανενεργό|Προεπιλογή Windows|Σίγαση κύριας|Εκκαθάριση|Πατήστε συνδυασμό πλήκτρων|Η συντόμευση δεν είναι διαθέσιμη|Άνοιγμα|Έξοδος|Δεν υπάρχει συσκευή|Δεν ήταν δυνατή η αποθήκευση|Πίσω|Ενεργό|Παράκαμψη|Ανάθεση|Μη διαθέσιμο|Επιβεβαίωση|Κοινόχρηστο|Αποκλειστικό|Κλίμακα|Κύριος διακόπτης|Ανενεργό|Μικρόφωνο|Loopback|Εφαρμογή|Συσκευές loopback|Επεξεργασία θέματος|Φόντο παραθύρου|Φόντο πλαισίων|Περιγράμματα|Τονισμός άκρων|Σκούρες επιφάνειες|Κύριο κείμενο|Δευτερεύον κείμενο|Χρώμα έμφασης|Ένδειξη δραστηριότητας|Κόκκινο σίγασης|Κωδικός θέματος και συγχρονισμός|Αντιγραφή κωδικού|Επικόλληση κωδικού|Εισαγωγή αρχείου|Εξαγωγή αρχείου|Ο κωδικός είναι έτοιμος · 10 χρώματα|Μη έγκυρος κωδικός θέματος|Επαναφορά χρωμάτων";
const BG:&str="Аудио миксер|Настройки|Входове|Добавяне|Премахване|Устройство|Активно|Заглушаване|Сила на звука|Шумов гейт|Праг|Еквалайзер|Бас|Средни|Високи|Компресор|Съотношение|Усилване|Изходи|Изход|Главен|Стартиране|Спиране|Заглушаване на всички|Готово|Смесване|Спряно|Аудио грешка|Общи|Аудио|Клавишни комбинации|Език|Тема|Тъмна|Циан|Маслинена|Светла|Стартиране с Windows|Скриване при затваряне|Драйвер|Буфер|Честота на дискретизация|Запазване|Отказ|Нулиране|Канал|Изключено|По подразбиране Windows|Заглушаване на главния звук|Изчистване|Натиснете клавишна комбинация|Комбинацията не е налична|Отваряне|Изход|Няма устройство|Настройките не могат да бъдат запазени|Назад|Включено|Заобикаляне|Задаване|Недостъпно|Потвърждение|Споделен|Изключителен|Скала|Главен превключвател|Изключено|Микрофон|Loopback|Приложение|Loopback устройства|Редактор на тема|Фон на прозореца|Фон на панелите|Контури|Подсветка на ръбовете|Тъмни повърхности|Основен текст|Вторичен текст|Акцентен цвят|Индикатор за активност|Червено при заглушаване|Код на тема и синхронизация|Копиране на код|Поставяне на код|Импортиране на файл|Експортиране на файл|Кодът е готов · 10 цвята|Невалиден код на тема|Нулиране на цветовете";
const SK:&str="Zvukový mixér|Nastavenia|Vstupy|Pridať|Odstrániť|Zariadenie|Aktívne|Stlmiť|Hlasitosť|Šumová brána|Prah|Ekvalizér|Basy|Stredy|Výšky|Kompresor|Pomer|Zosilnenie|Výstupy|Výstup|Hlavný|Spustiť|Zastaviť|Stlmiť všetko|Pripravené|Mixovanie|Zastavené|Chyba zvuku|Všeobecné|Zvuk|Klávesové skratky|Jazyk|Téma|Tmavá|Azúrová|Olivová|Svetlá|Spúšťať s Windows|Skryť pri zatvorení|Ovládač|Vyrovnávacia pamäť|Vzorkovacia frekvencia|Uložiť|Zrušiť|Obnoviť|Kanál|Vypnuté|Predvolené Windows|Stlmiť hlavný|Vymazať|Stlačte kombináciu klávesov|Skratka nie je dostupná|Otvoriť|Ukončiť|Žiadne zariadenie|Konfiguráciu sa nepodarilo uložiť|Späť|Zapnuté|Obísť|Priradiť|Nedostupné|Potvrdiť|Zdieľané|Výhradné|Mierka|Hlavný prepínač|Vypnuté|Mikrofón|Loopback|Aplikácia|Zariadenia loopback|Editor témy|Pozadie okna|Pozadie panelov|Okraje|Zvýraznenie okrajov|Tmavé plochy|Hlavný text|Doplnkový text|Farba zvýraznenia|Indikátor aktivity|Červená pri stlmení|Kód témy a synchronizácia|Kopírovať kód|Vložiť kód|Importovať súbor|Exportovať súbor|Kód pripravený · 10 farieb|Neplatný kód témy|Obnoviť farby";
const BE:&str="Аўдыямікшар|Налады|Уваходы|Дадаць|Выдаліць|Прылада|Актыўны|Заглушыць|Гучнасць|Шумавы гейт|Парог|Эквалайзер|Бас|Сярэднія|Высокія|Кампрэсар|Каэфіцыент|Узмацненне|Выхады|Выхад|Галоўны|Запусціць|Спыніць|Заглушыць усё|Гатова|Мікшаванне|Спынена|Памылка аўдыё|Агульныя|Аўдыё|Гарачыя клавішы|Мова|Тэма|Цёмная|Блакітная|Аліўкавая|Светлая|Запускаць з Windows|Згортваць пры закрыцці|Драйвер|Буфер|Частата дыскрэтызацыі|Захаваць|Скасаваць|Скінуць|Канал|Выключана|Па змаўчанні Windows|Заглушыць галоўны канал|Ачысціць|Націсніце спалучэнне клавіш|Спалучэнне недаступнае|Адкрыць|Выйсці|Няма прылады|Не ўдалося захаваць налады|Назад|Уключана|Абыход|Прызначыць|Недаступна|Пацвердзіць|Агульны доступ|Эксклюзіўны|Шкала|Пераключальнік майстра|Выключана|Мікрафон|Loopback|Праграма|Прылады Loopback|Рэдактар тэмы|Фон акна|Фон панэляў|Межы|Падсвятленне краёў|Цёмныя паверхні|Асноўны тэкст|Другасны тэкст|Колер акцэнту|Індыкатар актыўнасці|Чырвоны колер прыглушэння|Код тэмы і сінхранізацыя|Капіяваць код|Уставіць код|Імпартаваць з файла|Экспартаваць у файл|Код гатовы · 10 колераў|Няправільны код тэмы|Скінуць колеры";
const TABLES: [&str; 31] = [
    RU, EN, ES, ZH, PT, DE, JA, KO, HI, ID, FR, PL, ZHT, TR, AR, TH, UK, IT, CS, VI, NL, HU, SV,
    RO, FI, DA, NO, EL, BG, SK, BE,
];
pub fn no_audio_label(lang: usize) -> &'static str {
    [
        "Нет приложений со звуком",
        "No apps playing audio",
        "Sin aplicaciones con audio",
        "没有正在播放音频的应用",
        "Nenhum app com áudio",
        "Keine Apps mit Ton",
        "音声を再生中のアプリはありません",
        "오디오 재생 앱 없음",
        "ऑडियो चलाने वाला ऐप नहीं है",
        "Tidak ada aplikasi bersuara",
        "Aucune application audio active",
        "Brak aplikacji z dźwiękiem",
        "沒有正在播放音訊的應用程式",
        "Ses çalan uygulama yok",
        "لا توجد تطبيقات تشغّل الصوت",
        "ไม่มีแอปที่เล่นเสียง",
        "Немає застосунків зі звуком",
        "Nessuna app con audio",
        "Žádná aplikace se zvukem",
        "Không có ứng dụng phát âm thanh",
        "Geen apps met geluid",
        "Nincs hangot lejátszó alkalmazás",
        "Inga appar med ljud",
        "Nicio aplicație cu sunet",
        "Ei ääntä toistavia sovelluksia",
        "Ingen apps med lyd",
        "Ingen apper med lyd",
        "Καμία εφαρμογή με ήχο",
        "Няма приложения със звук",
        "Žiadna aplikácia so zvukom",
        "Няма праграм, якія прайграваюць гук",
    ][lang.min(30)]
}
pub fn cable_label(lang: usize) -> &'static str {
    [
        "Кабель",
        "Cable",
        "Cable",
        "线缆",
        "Cabo",
        "Kabel",
        "ケーブル",
        "케이블",
        "केबल",
        "Kabel",
        "Câble",
        "Kabel",
        "線纜",
        "Kablo",
        "كابل",
        "สายเคเบิล",
        "Кабель",
        "Cavo",
        "Kabel",
        "Cáp",
        "Kabel",
        "Kábel",
        "Kabel",
        "Cablu",
        "Kaapeli",
        "Kabel",
        "Kabel",
        "Καλώδιο",
        "Кабел",
        "Kábel",
        "Кабель",
    ][lang.min(30)]
}
pub fn sound_label(lang: usize) -> &'static str {
    [
        "Звуки интерфейса",
        "Interface sounds",
        "Sonidos de interfaz",
        "界面声音",
        "Sons da interface",
        "Oberflächentöne",
        "操作音",
        "인터페이스 소리",
        "इंटरफ़ेस ध्वनियाँ",
        "Suara antarmuka",
        "Sons d’interface",
        "Dźwięki interfejsu",
        "介面音效",
        "Arayüz sesleri",
        "أصوات الواجهة",
        "เสียงอินเทอร์เฟซ",
        "Звуки інтерфейсу",
        "Suoni interfaccia",
        "Zvuky rozhraní",
        "Âm giao diện",
        "Interfacegeluiden",
        "Felülethangok",
        "Gränssnittsljud",
        "Sunete interfață",
        "Käyttöliittymän äänet",
        "Grænsefladelyde",
        "Grensesnittlyder",
        "Ήχοι διεπαφής",
        "Звуци на интерфейса",
        "Zvuky rozhrania",
        "Гукі інтэрфейсу",
    ][lang.min(30)]
}
pub fn sound_short_label(lang: usize) -> &'static str {
    [
        "Звук",
        "SFX",
        "Sonido",
        "音效",
        "Sons",
        "Ton",
        "効果音",
        "효과음",
        "ध्वनि",
        "Suara",
        "Son",
        "Dźwięk",
        "音效",
        "Ses",
        "صوت",
        "เสียง",
        "Звук",
        "Suono",
        "Zvuk",
        "Âm thanh",
        "Geluid",
        "Hang",
        "Ljud",
        "Sunet",
        "Ääni",
        "Lyd",
        "Lyd",
        "Ήχος",
        "Звук",
        "Zvuk",
        "Гук",
    ][lang.min(30)]
}
pub fn test_sound_label(lang: usize) -> &'static str {
    [
        "Тест",
        "Test sound",
        "Probar",
        "测试",
        "Testar",
        "Test",
        "テスト",
        "테스트",
        "परीक्षण",
        "Uji",
        "Test",
        "Test",
        "測試",
        "Dene",
        "اختبار",
        "ทดสอบ",
        "Тест",
        "Prova",
        "Test",
        "Thử",
        "Test",
        "Teszt",
        "Test",
        "Test",
        "Testi",
        "Test",
        "Test",
        "Δοκιμή",
        "Тест",
        "Test",
        "Тэст",
    ][lang.min(30)]
}
pub fn icon_label(lang: usize) -> &'static str {
    [
        "Значки",
        "Icons",
        "Iconos",
        "圖示",
        "Ícones",
        "Symbole",
        "アイコン",
        "아이콘",
        "आइकन",
        "Ikon",
        "Icônes",
        "Ikony",
        "圖示",
        "Simgeler",
        "الأيقونات",
        "ไอคอน",
        "Значки",
        "Icone",
        "Ikony",
        "Biểu tượng",
        "Pictogrammen",
        "Ikonok",
        "Ikoner",
        "Pictograme",
        "Kuvakkeet",
        "Ikoner",
        "Ikoner",
        "Εικονίδια",
        "Икони",
        "Ikony",
        "Значкі",
    ][lang.min(30)]
}
pub fn text(lang: usize, key: T) -> &'static str {
    TABLES[lang.min(TABLES.len() - 1)]
        .split('|')
        .nth(key as usize)
        .or_else(|| EN.split('|').nth(key as usize))
        .unwrap_or("")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete() {
        for t in TABLES {
            assert_eq!(t.split('|').count(), T::Count as usize);
        }
    }
}
