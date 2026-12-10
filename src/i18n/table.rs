use super::{formats, texts};
use std::fmt::Display;

texts! {
    // Link box and header
    paste_link_first => "Paste a link first.", "Pega un enlace primero.", "Cole um link primeiro.";
    not_a_video_link => "That doesn't look like a video link.", "Eso no parece un enlace de video.", "Isso não parece um link de vídeo.";
    unsupported_link => "yt-dlp doesn't support this link. See the list of supported sites.", "yt-dlp no admite este enlace. Consulta la lista de sitios compatibles.", "Esse link não é suportado pelo yt-dlp. Veja a lista de sites suportados.";
    url_hint => "Paste the URL of a video, playlist or post…", "Pega la URL de un video, playlist o publicación…", "Cole a URL do vídeo, playlist ou post…";
    download => "Download", "Descargar", "Baixar";
    save_to => "Save to", "Guardar en", "Salvar em";
    change_ellipsis => "Change…", "Cambiar…", "Trocar…";
    choose_ellipsis => "Choose…", "Elegir…", "Escolher…";
    settings => "Settings", "Ajustes", "Configurações";
    open_folder => "Open folder", "Abrir carpeta", "Abrir pasta";
    checking_tools => "checking yt-dlp and ffmpeg…", "verificando yt-dlp y ffmpeg…", "verificando yt-dlp e ffmpeg…";
    ytdlp_missing => "yt-dlp not found", "yt-dlp no encontrado", "yt-dlp não encontrado";
    ffmpeg_missing => "ffmpeg not found", "ffmpeg no encontrado", "ffmpeg não encontrado";
    update_available => "update available", "actualización disponible", "atualização disponível";
    updating_ytdlp => "Updating yt-dlp…", "Actualizando yt-dlp…", "Atualizando yt-dlp…";
    update_ytdlp => "Update yt-dlp", "Actualizar yt-dlp", "Atualizar yt-dlp";
    ytdlp_updated => "yt-dlp updated.", "yt-dlp actualizado.", "yt-dlp atualizado.";
    cant_run_ytdlp => "couldn't run yt-dlp", "no se pudo ejecutar yt-dlp", "não foi possível rodar o yt-dlp";
    downloading_new_app => "Downloading the new downrust…", "Descargando el nuevo downrust…", "Baixando o downrust novo…";
    wait_downloads_to_update => "Wait for the downloads to finish to update downrust.", "Espera a que terminen las descargas para actualizar downrust.", "Espere os downloads terminarem para atualizar o downrust.";
    offline => "No connection. Downloads continue when the network is back.", "Sin conexión. Las descargas continúan cuando vuelva la red.", "Sem conexão. Os downloads continuam quando a rede voltar.";
    try_now => "Try now", "Intentar ahora", "Tentar agora";

    // Format and quality boxes
    favorites => "Favorites", "Favoritos", "Favoritos";
    favorites_menu_hint => "Use the star next to the boxes to pin the current combination.", "Usa la estrella junto a los selectores para fijar la combinación actual.", "Use a estrela ao lado das caixas para fixar a combinação atual.";
    video => "Video", "Video", "Vídeo";
    audio => "Audio", "Audio", "Áudio";
    audio_only => "Audio only", "Solo audio", "Só áudio";
    favorite => "Favorite this combination", "Marcar esta combinación como favorita", "Favoritar esta combinação";
    unfavorite => "Remove this combination from favorites", "Quitar esta combinación de favoritos", "Tirar esta combinação dos favoritos";
    best => "Best", "Mejor", "Melhor";
    best_lower => "best", "mejor", "melhor";
    up_to_4320p => "up to 4320p", "hasta 4320p", "até 4320p";
    lossless => "lossless", "sin pérdida", "sem perda";
    no_reencode => "no re-encoding", "sin recodificar", "sem reconverter";
    any_codec => "any codec", "cualquier códec", "qualquer codec";
    compatible => "compatible", "compatible", "compatível";
    smallest_file => "smallest file", "archivo más pequeño", "menor arquivo";
    uncompressed => "uncompressed", "sin compresión", "sem compressão";

    // Queue
    queue => "Queue", "Cola", "Fila";
    clear_done => "Clear finished", "Limpiar completados", "Limpar concluídos";
    no_downloads_yet => "No downloads yet", "Aún no hay descargas", "Nenhum download ainda";
    empty_hint => "Paste a link from YouTube, X, Instagram, TikTok or any other site yt-dlp supports.", "Pega un enlace de YouTube, X, Instagram, TikTok u otro sitio compatible con yt-dlp.", "Cole um link do YouTube, X, Instagram, TikTok ou de outro site suportado pelo yt-dlp.";
    ctrl_v_hint => "Ctrl+V anywhere in the window pastes the URL into the field.", "Ctrl+V en cualquier parte de la ventana pega la URL en el campo.", "Ctrl+V em qualquer lugar da janela cola a URL no campo.";
    queue_empty => "Nothing in the queue", "Nada en la cola", "Nada na fila";
    in_queue => "queued", "en cola", "na fila";
    paused_lower => "paused", "en pausa", "pausado";
    failed_lower => "failed", "con error", "erro";
    waiting_network_lower => "waiting for network", "esperando la red", "aguardando rede";
    col_title => "Title", "Título", "Título";
    col_site => "Site", "Sitio", "Site";
    col_format => "Format", "Formato", "Formato";
    col_size => "Size", "Tamaño", "Tamanho";
    col_progress => "Progress", "Progreso", "Progresso";
    col_status => "Status", "Estado", "Status";
    st_queued => "Queued", "En cola", "Na fila";
    st_reading => "Reading…", "Leyendo…", "Lendo…";
    st_stalled => "No progress for 10 s", "Sin progreso en 10 s", "Sem progresso 10 s";
    st_downloading => "Downloading", "Descargando", "Baixando";
    st_converting => "Converting", "Convirtiendo", "Convertendo";
    st_paused => "Paused", "En pausa", "Pausado";
    st_done => "Done", "Completado", "Concluído";
    st_already_had => "Already downloaded", "Ya descargado", "Já baixado";
    st_waiting_network => "Waiting for network", "Esperando la red", "Aguardando rede";
    st_trying_mirror => "Trying mirror", "Probando espejo", "Tentando espelho";
    st_error => "Error", "Error", "Erro";
    pause => "Pause", "Pausar", "Pausar";
    resume => "Resume", "Reanudar", "Retomar";
    try_again => "Try again", "Reintentar", "Tentar de novo";
    download_again => "Download again", "Descargar de nuevo", "Baixar de novo";
    show_in_folder => "Show in folder", "Mostrar en la carpeta", "Mostrar na pasta";
    cancel_delete_partial => "Cancel and delete the partial file", "Cancelar y borrar el archivo parcial", "Cancelar e apagar o arquivo parcial";
    remove_from_list => "Remove from list", "Quitar de la lista", "Tirar da lista";
    use_browser_cookies => "Use browser cookies…", "Usar cookies del navegador…", "Usar cookies do navegador…";
    change_folder => "Change folder…", "Cambiar carpeta…", "Trocar pasta…";
    hide_log => "Hide log", "Ocultar registro", "Esconder log";
    open_full_log => "Open full log", "Abrir registro completo", "Abrir log completo";
    mirror => "Mirror", "Espejo", "Espelho";
    ytdlp_ended_early => "ERROR: yt-dlp ended without finishing", "ERROR: yt-dlp terminó sin completar", "ERROR: o yt-dlp terminou sem concluir";

    // Error kinds
    needs_login => "Needs login", "Requiere iniciar sesión", "Precisa de login";
    network_failed => "Network failure", "Fallo de red", "Falha de rede";
    no_space => "Out of space", "Sin espacio", "Sem espaço";
    unsupported_site => "Site not supported", "Sitio no compatible", "Site não suportado";
    nothing_to_download => "Nothing to download at this link", "Nada que descargar en este enlace", "Nada para baixar nesse link";
    failed => "Failed", "Falló", "Falhou";

    // Mirrors
    no_mirror_for_site => "No mirror for this site.", "No hay espejo para este sitio.", "Sem espelho para esse site.";
    no_mirror_set => "No mirror configured.", "Ningún espejo configurado.", "Nenhum espelho configurado.";
    invalid_link => "Invalid link.", "Enlace no válido.", "Link inválido.";

    // Self-update
    cant_extract => "couldn't extract the package", "no se pudo extraer el paquete", "não foi possível extrair o pacote";

    // Dialogs
    cancel => "Cancel", "Cancelar", "Cancelar";
    back => "Back", "Volver", "Voltar";
    keep_downloading => "Keep downloading", "Seguir descargando", "Continuar baixando";
    close_and_cancel => "Close and cancel", "Cerrar y cancelar", "Fechar e cancelar";
    close_one_active => "Close with 1 download in progress?", "¿Cerrar con 1 descarga en curso?", "Fechar com 1 download em andamento?";

    // Playlist
    playlist_empty => "The playlist came back empty.", "La playlist llegó vacía.", "A playlist veio vazia.";
    link_is_playlist => "This link is a playlist", "Este enlace es una playlist", "Esse link é uma playlist";
    reading_playlist => "Reading playlist…", "Leyendo playlist…", "Lendo playlist…";
    big_playlists_slow => "Large playlists can take a few seconds.", "Las playlists grandes pueden tardar unos segundos.", "Playlists grandes podem levar alguns segundos.";
    cant_read_playlist => "Couldn't read the playlist", "No se pudo leer la playlist", "Não foi possível ler a playlist";
    check_connection => "Check the connection and the link, and try again.", "Revisa la conexión y el enlace, y vuelve a intentarlo.", "Verifique a conexão e o link, e tente de novo.";
    download_one_video => "Download 1 video", "Descargar 1 video", "Baixar 1 vídeo";
    pick_videos_ellipsis => "Choose videos…", "Elegir videos…", "Escolher vídeos…";
    pick_videos => "Choose videos", "Elegir videos", "Escolher vídeos";
    select_all => "Select all", "Marcar todos", "Marcar todos";

    // Settings
    tab_basic => "Basic", "Básico", "Básico";
    tab_advanced => "Advanced", "Avanzado", "Avançado";
    close => "Close", "Cerrar", "Fechar";
    restore_defaults => "Restore defaults", "Restaurar predeterminados", "Restaurar padrões";
    save => "Save", "Guardar", "Salvar";
    changed_one => "You changed 1 setting and didn't save.", "Cambiaste 1 ajuste y no lo guardaste.", "Você mudou 1 configuração e não salvou.";
    discard_changes_q => "Discard changes?", "¿Descartar los cambios?", "Descartar alterações?";
    discard => "Discard", "Descartar", "Descartar";
    restore_defaults_q => "Restore the defaults?", "¿Restaurar los valores predeterminados?", "Restaurar os padrões?";
    restore => "Restore", "Restaurar", "Restaurar";
    restore_note => "Language, folder, formats, favorites and advanced options go back to default. The cookie permission stays.", "El idioma, la carpeta, los formatos, los favoritos y las opciones avanzadas vuelven a su valor predeterminado. El permiso de cookies se mantiene.", "Idioma, pasta, formatos, favoritos e opções avançadas voltam ao padrão. A permissão de cookies continua.";
    language => "Language", "Idioma", "Idioma";
    default_folder => "Default folder", "Carpeta predeterminada", "Pasta padrão";
    playlist_subfolder => "Save into a subfolder named after the playlist", "Guardar en una subcarpeta con el nombre de la playlist", "Salvar numa subpasta com o nome da playlist";
    concurrent_downloads => "Simultaneous downloads", "Descargas simultáneas", "Downloads simultâneos";
    format_on_open => "Format on start", "Formato al abrir", "Formato ao abrir";
    remember_last => "Remember the last one used", "Recordar el último usado", "Lembrar o último usado";
    file_exists => "File already exists", "El archivo ya existe", "Arquivo já existe";
    when_done => "When finished", "Al terminar", "Ao terminar";
    open_folder_when_done => "Open the folder when the queue finishes", "Abrir la carpeta cuando termine la cola", "Abrir a pasta quando a fila terminar";
    combinations => "Combinations", "Combinaciones", "Combinações";
    no_favorites => "None. Use ☆ next to the format and quality boxes.", "Ninguna. Usa ☆ junto a los selectores de formato y calidad.", "Nenhuma. Use ☆ ao lado das caixas de formato e qualidade.";
    favorites_order => "They show at the top of the format box, in this order. × removes.", "Aparecen arriba en el selector de formato, en este orden. × quita.", "Aparecem no topo da caixa de formato, nesta ordem. × remove.";
    remove_favorite => "Remove from favorites", "Quitar de favoritos", "Remover dos favoritos";
    preferred_codec => "Preferred codec", "Códec preferido", "Codec preferido";
    codec_note => "AV1 and VP9 make smaller files, but not every player opens them. It's a preference: if there's none, it downloads what there is.", "AV1 y VP9 generan archivos más pequeños, pero no todos los reproductores los abren. Es una preferencia: si no hay, descarga lo que haya.", "AV1 e VP9 dão arquivos menores, mas nem todo player abre. É uma preferência: se não houver, baixa o que tiver.";
    codec_any => "Any (best quality)", "Cualquiera (mejor calidad)", "Qualquer (melhor qualidade)";
    codec_h264 => "H.264 (plays everywhere)", "H.264 (se abre en cualquier lugar)", "H.264 (abre em qualquer lugar)";
    codec_av1 => "AV1 (smallest file)", "AV1 (archivo más pequeño)", "AV1 (menor arquivo)";
    max_fps => "Max FPS", "FPS máximo", "FPS máximo";
    no_limit => "No limit", "Sin límite", "Sem limite";
    no_limit_lower => "no limit", "sin límite", "sem limite";
    normalize_volume => "Normalize volume", "Normalizar volumen", "Normalizar volume";
    loudnorm_note => "Adjust volume (loudnorm) when converting to audio", "Ajustar el volumen (loudnorm) al convertir a audio", "Ajustar volume (loudnorm) ao converter para áudio";
    file => "File", "Archivo", "Arquivo";
    file_name => "File name", "Nombre del archivo", "Nome do arquivo";
    embed_in_file => "Embed in the file", "Incrustar en el archivo", "Embutir no arquivo";
    cover => "Cover", "Portada", "Capa";
    metadata => "Metadata", "Metadatos", "Metadados";
    chapters => "Chapters", "Capítulos", "Capítulos";
    subtitles => "Subtitles", "Subtítulos", "Legendas";
    auto_subs => "Include automatic subtitles", "Incluir subtítulos automáticos", "Incluir legendas automáticas";
    sub_embed => "Embed in the video", "Incrustar en el video", "Embutir no vídeo";
    sub_file => "Separate file", "Archivo aparte", "Arquivo separado";
    sponsorblock_note => "YouTube only. Uses the public sponsor.ajay.app database.", "Solo YouTube. Usa la base pública de sponsor.ajay.app.", "Só YouTube. Usa a base pública do sponsor.ajay.app.";
    sb_off => "Off", "Desactivado", "Desligado";
    sb_mark => "Mark sponsors as chapters", "Marcar patrocinios como capítulos", "Marcar patrocínios como capítulos";
    sb_remove => "Cut sponsors from the video", "Quitar los patrocinios del video", "Cortar patrocínios do vídeo";
    exists_skip => "Skip and mark \"Already downloaded\"", "Omitir y marcar \"Ya descargado\"", "Pular e marcar \"Já baixado\"";
    exists_redownload => "Download again and replace", "Descargar de nuevo y reemplazar", "Baixar de novo e substituir";
    network => "Network", "Red", "Rede";
    speed_limit => "Speed limit", "Límite de velocidad", "Limite de velocidade";
    rate_example => "e.g. 5M, 800K", "ej.: 5M, 800K", "ex.: 5M, 800K";
    rate_limit_hint => "Use a number with K, M or G, like 5M or 800K.", "Usa un número con K, M o G, como 5M u 800K.", "Use um número com K, M ou G, como 5M ou 800K.";
    proxy_hint => "Use the format scheme://host:port, like socks5://127.0.0.1:1080.", "Usa el formato esquema://host:puerto, como socks5://127.0.0.1:1080.", "Use o formato esquema://host:porta, como socks5://127.0.0.1:1080.";
    browser_cookies => "Browser cookies", "Cookies del navegador", "Cookies do navegador";
    none => "None", "Ninguno", "Nenhum";
    revoke => "Revoke", "Revocar", "Revogar";
    cookies_note => "Used only when the site asks for login (Instagram, X). They're read at download time and sent only to the video's site.", "Se usan solo cuando el sitio pide iniciar sesión (Instagram, X). Se leen al descargar y se envían solo al sitio del video.", "Usados só quando o site pede login (Instagram, X). São lidos na hora do download e enviados apenas ao site do vídeo.";
    mirrors_no_login => "Mirrors (no login)", "Espejos (sin sesión)", "Espelhos (sem login)";
    try_mirror => "Try a mirror when yt-dlp fails", "Probar un espejo cuando yt-dlp falle", "Tentar espelho quando o yt-dlp falhar";
    own_domain => "custom domain…", "dominio propio…", "domínio próprio…";
    mirrors_note => "Third-party services: they receive the post's link. Order: yt-dlp → mirror → cookies (if allowed).", "Servicios de terceros: reciben el enlace de la publicación. Orden: yt-dlp → espejo → cookies (si están permitidas).", "Serviços de terceiros: eles recebem o link do post. Ordem: yt-dlp → espelho → cookies (se permitidos).";
    not_now => "Not now", "Ahora no", "Agora não";
    allow => "Allow", "Permitir", "Permitir";
    cookies_consent_note => "They're read only at download time and sent only to the video's site. You can revoke this in Settings. Anyone with access to this computer account can also download as you.", "Se leen solo al descargar y se envían solo al sitio del video. Puedes revocarlo en Ajustes. Quien tenga acceso a esta cuenta del equipo también podrá descargar como tú.", "Eles são lidos só na hora do download e enviados apenas ao site do vídeo. Você pode revogar em Configurações. Quem tiver acesso a esta conta do Windows também poderá baixar como você.";

    // Settings validation
    template_empty => "The file name can't be empty.", "El nombre del archivo no puede estar vacío.", "O nome do arquivo não pode ficar vazio.";
    template_unclosed => "A %(field)s isn't closed.", "Falta cerrar un %(campo)s.", "Falta fechar um %(campo)s.";
}

formats! {
    mirror_no_video(mirror: &str) => "{mirror}: no video in this post", "{mirror}: no hay video en esta publicación", "{mirror}: nenhum vídeo nesse post";
    template_unknown(k: &str) => "Unknown field: %({k})s.", "Campo desconocido: %({k})s.", "Campo desconhecido: %({k})s.";
    template_unknown_hint(k: &str, s: &str) => "Unknown field: %({k})s. Did you mean %({s})s?", "Campo desconocido: %({k})s. ¿Quisiste decir %({s})s?", "Campo desconhecido: %({k})s. Você quis dizer %({s})s?";
    cant_write_missing(dir: impl Display) => "Can't write to {dir} (the folder doesn't exist or the drive isn't connected).", "No se puede escribir en {dir} (la carpeta no existe o el disco no está conectado).", "Não é possível gravar em {dir} (a pasta não existe ou o disco não está conectado).";
    cant_write(dir: impl Display, e: impl Display) => "Can't write to {dir}: {e}", "No se puede escribir en {dir}: {e}", "Não é possível gravar em {dir}: {e}";
    download_failed(e: impl Display) => "download failed: {e}", "falló la descarga: {e}", "download falhou: {e}";
    no_permission(e: impl Display) => "no permission in downrust's folder ({e})", "sin permiso en la carpeta de downrust ({e})", "sem permissão na pasta do downrust ({e})";
    cant_update_app(e: impl Display) => "Couldn't update downrust: {e}", "No se pudo actualizar downrust: {e}", "Não foi possível atualizar o downrust: {e}";
    cant_start_ytdlp(e: impl Display) => "Couldn't start yt-dlp ({e})", "No se pudo iniciar yt-dlp ({e})", "Não foi possível iniciar o yt-dlp ({e})";
    cant_update(reason: impl Display) => "Couldn't update: {reason}", "No se pudo actualizar: {reason}", "Não foi possível atualizar: {reason}";
    update_to(v: impl Display) => "Update to v{v}", "Actualizar a v{v}", "Atualizar para v{v}";
    close_n_active(n: impl Display) => "Close with {n} downloads in progress?", "¿Cerrar con {n} descargas en curso?", "Fechar com {n} downloads em andamento?";
    and_n_queued(n: impl Display) => " and the {n} in the queue", " y las {n} de la cola", " e os {n} da fila";
    close_note(queued: impl Display) => "The downloads in progress{queued} will be canceled. Partial files stay in the folder and resume when you download the same link again.", "Las descargas en curso{queued} se cancelarán. Los archivos parciales quedan en la carpeta y se reanudan cuando vuelvas a descargar el mismo enlace.", "Os downloads em andamento{queued} serão cancelados. Os arquivos parciais ficam na pasta e são retomados quando você baixar o mesmo link de novo.";
    n_downloading(n: impl Display) => "{n} downloading", "{n} descargando", "{n} baixando";
    n_done(n: impl Display) => "{n} done", "{n} completadas", "{n} concluídos";
    speed_left(speed: impl Display, left: impl Display) => "{speed} · {left} left", "{speed} · quedan {left}", "{speed} · {left} restantes";
    videos_found(n: impl Display) => "{n} videos found so far", "{n} videos encontrados hasta ahora", "{n} vídeos encontrados até agora";
    download_n_videos(n: impl Display) => "Download {n} videos", "Descargar {n} videos", "Baixar {n} vídeos";
    download_all(n: impl Display) => "Download all {n} videos", "Descargar los {n} videos", "Baixar todos os {n} vídeos";
    n_videos(n: impl Display, extra: impl Display) => "· {n} videos{extra}", "· {n} videos{extra}", "· {n} vídeos{extra}";
    n_skipped(n: impl Display) => "{n} private or removed videos will be skipped.", "Se omitirán {n} videos privados o eliminados.", "{n} vídeos privados ou removidos serão pulados.";
    only_this_video(v: impl Display) => "Only this video · {v}", "Solo este video · {v}", "Só este vídeo · {v}";
    format_save_in(preset: impl Display, place: impl Display) => "Format: {preset} · Save to {place}", "Formato: {preset} · Guardar en {place}", "Formato: {preset} · Salvar em {place}";
    n_of_total_selected(n: impl Display, total: impl Display) => "{n} of {total} selected", "{n} de {total} seleccionados", "{n} de {total} selecionados";
    changed_n(n: impl Display) => "You changed {n} settings and didn't save.", "Cambiaste {n} ajustes y no los guardaste.", "Você mudou {n} configurações e não salvou.";
    preview(p: impl Display) => "Preview: {p}", "Vista previa: {p}", "Prévia: {p}";
    fields_list(f: impl Display) => "Fields: {f}", "Campos: {f}", "Campos: {f}";
    allowed_on(d: impl Display) => "Allowed on {d}", "Permitido el {d}", "Permitido em {d}";
    allow_cookies_q(b: impl Display) => "Allow reading {b} cookies?", "¿Permitir leer las cookies de {b}?", "Permitir ler cookies do {b}?";
    cookies_consent(b: impl Display) => "downrust will pass {b}'s cookies to yt-dlp, to download posts that need login (Instagram, X).", "downrust pasará las cookies de {b} a yt-dlp para descargar publicaciones que requieren iniciar sesión (Instagram, X).", "O downrust vai passar os cookies do {b} para o yt-dlp, para baixar posts que exigem login (Instagram, X).";
    system_lang(name: impl Display) => "System ({name})", "Sistema ({name})", "Sistema ({name})";
}
