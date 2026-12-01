//! SmartAtendy: o que o fork acrescenta ao RustDesk, num lugar só (`MUDANCAS-SMARTATENDY.md`).
//!
//! As alterações são as do `docs/fork/fork-rustdesk.md` do SmartAtendy:
//! - 1: o nome que aparece é "SmartAtendy"; o executável é `smartatendy-remoto.exe`;
//! - 3: o servidor e a chave do Servidor Remoto entram na compilação (`RENDEZVOUS_SERVER` e `RS_PUB_KEY`), e
//!   sem eles o crate não compila: nunca sai um Remoto que caia nos servidores públicos do RustDesk;
//! - 4: a verificação de atualização do original desligada (a atualização vem pelo instalador do agente);
//! - 5: o modo cliente, controlado pelo agente, ligado pela marca `modo-cliente.txt` ao lado do executável
//!   (o instalador do agente a põe em `%ProgramFiles%\SmartAtendy\remoto\`): sem janela principal, sem ícone
//!   na bandeja, configurações bloqueadas, só conexões de entrada;
//! - 7: as permissões padrão do modo cliente;
//! - 9: o serviço do Windows `SmartAtendyRemoto` (o nome interno do RustDesk, o `APP_NAME`);
//! - 10: `--sessao-windows N`, a sessão do Windows que o serviço do Remoto atende;
//! - a pendência da senha: `--password -` lê a senha de uma linha da entrada padrão.
//!
//! O custom.txt do RustDesk (a configuração assinada pela chave deles) não é lido: a configuração do
//! SmartAtendy vem toda daqui.

use base::config::keys;
use hbb_common::config;
use std::path::PathBuf;
use std::sync::OnceLock;

/// O nome que aparece nas telas e nos textos (alteração 1).
pub const NOME: &str = "SmartAtendy";

/// O nome interno, o `APP_NAME` do RustDesk: o nome do serviço do Windows (alteração 9), das pastas de
/// configuração (`%AppData%\SmartAtendyRemoto`), dos canais de IPC e das chaves do registro. Não é
/// "SmartAtendy" para não se misturar com o agente: o RustDesk procura e mata `{APP_NAME}.exe` e apaga a pasta
/// `%ProgramFiles%\{APP_NAME}` em alguns caminhos, e lá estão o `smartatendy.exe` e o serviço do agente.
pub const NOME_INTERNO: &str = "SmartAtendyRemoto";

/// O executável do Remoto (alteração 1). O do Flutter sai com este nome (`flutter/windows/CMakeLists.txt`).
pub const EXECUTAVEL: &str = "smartatendy-remoto.exe";

/// O esquema de URI (alteração 8), sem o `://`.
pub const ESQUEMA_URI: &str = "smartatendy-remoto";

/// A versão do fork, `{versao_original}-sa.{n}`. A versão que o RustDesk informa às outras pontas continua a
/// do original (`crate::VERSION`), porque entra na negociação entre elas.
pub const VERSAO: &str = "1.5.3-sa.2";

/// A marca do modo cliente (alteração 5): um arquivo com este nome na pasta do executável.
pub const MARCA_DO_MODO_CLIENTE: &str = "modo-cliente.txt";

/// O endereço do Servidor Remoto (`remoto.{DOMINIO}`), da variável de ambiente da compilação (alteração 3).
pub const SERVIDOR: &str = env!(
    "RENDEZVOUS_SERVER",
    "SmartAtendy (alteração 3): defina RENDEZVOUS_SERVER na compilação, com o endereço do Servidor Remoto \
     (remoto.<domínio>). Sem ele o Remoto cairia nos servidores públicos do RustDesk."
);

/// A chave pública do `hbbs` do Servidor Remoto (o conteúdo do `id_ed25519.pub`), da compilação (alteração 3).
pub const CHAVE: &str = env!(
    "RS_PUB_KEY",
    "SmartAtendy (alteração 3): defina RS_PUB_KEY na compilação, com a chave pública do hbbs do Servidor \
     Remoto (o conteúdo do id_ed25519.pub do servidor)."
);

/// A chave pública dos servidores do RustDesk (a `RS_PUB_KEY` do `hbb_common`), que o fork nunca aceita.
const CHAVE_DO_RUSTDESK: &str = "OeVuKk5nlHiXp+APNn0Y3pC1Iwpwn44JGqrQCsWqmBw=";

const _: () = assert!(
    !SERVIDOR.is_empty(),
    "SmartAtendy (alteração 3): RENDEZVOUS_SERVER está vazio; use o endereço do Servidor Remoto (remoto.<domínio>)."
);
const _: () = assert!(
    !contem(SERVIDOR, "rustdesk.com") && !contem(SERVIDOR, "://") && !tem_espaco(SERVIDOR),
    "SmartAtendy (alteração 3): RENDEZVOUS_SERVER tem de ser só o endereço do Servidor Remoto do SmartAtendy \
     (remoto.<domínio>), sem http:// e sem espaços, e nunca um servidor do RustDesk."
);
const _: () = assert!(
    CHAVE.len() == 44 && !tem_espaco(CHAVE),
    "SmartAtendy (alteração 3): RS_PUB_KEY tem de ser a chave pública do hbbs (44 caracteres, o id_ed25519.pub)."
);
const _: () = assert!(
    !iguais(CHAVE, CHAVE_DO_RUSTDESK),
    "SmartAtendy (alteração 3): RS_PUB_KEY é a chave dos servidores do RustDesk; use a do hbbs do SmartAtendy."
);

/// O custom.txt do RustDesk não é lido (`common::load_custom_client`).
pub const IGNORA_O_CUSTOM_TXT: bool = true;

/// A verificação de atualização do original fica desligada (alteração 4; `common::do_check_software_update`).
pub const SEM_ATUALIZACAO_DO_ORIGINAL: bool = true;

/// Põe a configuração do SmartAtendy no lugar da do custom.txt. Roda no começo de cada processo do Remoto
/// (`common::load_custom_client`), antes de qualquer leitura da configuração, e pode rodar mais de uma vez.
pub fn aplicar() {
    *config::APP_NAME.write().unwrap() = NOME_INTERNO.to_owned();
    let cliente = modo_cliente();

    // Fixas: o RustDesk usa estas no lugar do que estiver salvo e não deixa mudar.
    let mut fixas = vec![
        // Alteração 3: o Servidor Remoto do SmartAtendy; o relay e a API saem do mesmo endereço.
        (keys::OPTION_CUSTOM_RENDEZVOUS_SERVER, SERVIDOR),
        (keys::OPTION_KEY, CHAVE),
        (keys::OPTION_RELAY_SERVER, ""),
        (keys::OPTION_API_SERVER, ""),
        // Alteração 4: nada de atualização automática do original.
        (keys::OPTION_ALLOW_AUTO_UPDATE, "N"),
    ];
    if cliente {
        fixas.extend([
            // A senha é a que o agente define (`--password`); a temporária do RustDesk fica desligada.
            (keys::OPTION_VERIFICATION_METHOD, "use-permanent-password"),
            // Só pela senha: o consentimento é dado no agente (no ícone da bandeja dele), não aqui.
            (keys::OPTION_APPROVE_MODE, "password"),
            // A janela de conexão nunca se esconde: o cliente vê o técnico e tem o Encerrar (alteração 6).
            ("allow-hide-cm", "N"),
            (keys::OPTION_ALLOW_REMOTE_CONFIG_MODIFICATION, "N"),
            (keys::OPTION_ENABLE_LAN_DISCOVERY, "N"),
        ]);
    }
    inserir(&config::OVERWRITE_SETTINGS, &fixas);
    inserir(
        &config::OVERWRITE_LOCAL_SETTINGS,
        &[(keys::OPTION_ENABLE_CHECK_UPDATE, "N")], // alteração 4
    );

    // Embutidas (as do custom.txt): sem "Powered by" com o link do RustDesk, sem os cartões de ajuda.
    let mut embutidas = vec![
        (keys::OPTION_HIDE_POWERED_BY_ME, "Y"),
        (keys::OPTION_HIDE_HELP_CARDS, "Y"),
    ];
    if cliente {
        embutidas.extend([
            // Alteração 5: sem ícone próprio na bandeja (o ícone é o do agente).
            (keys::OPTION_HIDE_TRAY, "Y"),
            (keys::OPTION_HIDE_STOP_SERVICE, "Y"),
            // O agente ainda define a senha pela linha de comando com as configurações bloqueadas.
            (keys::OPTION_ALLOW_COMMAND_LINE_SETTINGS_WHEN_SETTINGS_DISABLED, "Y"),
        ]);
    }
    inserir(&config::BUILTIN_SETTINGS, &embutidas);

    if cliente {
        // Alteração 5: configurações bloqueadas, sem instalação, sem conta, sem catálogo, só entrada.
        inserir(
            &config::HARD_SETTINGS,
            &[
                ("conn-type", "incoming"),
                ("disable-settings", "Y"),
                ("disable-installation", "Y"),
                ("disable-account", "Y"),
                ("disable-ab", "Y"),
            ],
        );
        // Alteração 7: teclado e mouse, clipboard, arquivos e terminal ligados; áudio desligado. São o
        // padrão: o agente ainda pode mudar uma delas com `--option` (o administrador, pela linha de comando).
        inserir(
            &config::DEFAULT_SETTINGS,
            &[
                (keys::OPTION_ENABLE_KEYBOARD, "Y"),
                (keys::OPTION_ENABLE_CLIPBOARD, "Y"),
                (keys::OPTION_ENABLE_FILE_TRANSFER, "Y"),
                (keys::OPTION_ENABLE_TERMINAL, "Y"),
                (keys::OPTION_ENABLE_AUDIO, "N"),
            ],
        );
    }
}

fn inserir(
    mapa: &std::sync::RwLock<std::collections::HashMap<String, String>>,
    pares: &[(&str, &str)],
) {
    let mut mapa = mapa.write().unwrap();
    for (chave, valor) in pares {
        mapa.insert((*chave).to_owned(), (*valor).to_owned());
    }
}

/// O modo cliente (alteração 5): a marca `modo-cliente.txt` na pasta do executável. A pasta é a do programa
/// (`%ProgramFiles%\SmartAtendy\remoto\`), que só os administradores mudam.
pub fn modo_cliente() -> bool {
    static MODO_CLIENTE: OnceLock<bool> = OnceLock::new();
    *MODO_CLIENTE.get_or_init(|| {
        pasta_do_executavel().map_or(false, |pasta| pasta.join(MARCA_DO_MODO_CLIENTE).is_file())
    })
}

fn pasta_do_executavel() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(|pasta| pasta.to_path_buf())
}

/// No modo cliente, a instalação é a que o instalador do agente fez (ADR 0031): a pasta e o executável de
/// agora, e não a pasta padrão do RustDesk. É o que faz o `is_installed()` do original valer ali (o
/// `--password` depende dele). Devolve `(pasta, executável)`.
pub fn instalacao_do_cliente() -> Option<(String, String)> {
    if !modo_cliente() {
        return None;
    }
    let executavel = std::env::current_exe().ok()?;
    let pasta = executavel.parent()?;
    Some((
        pasta.to_string_lossy().trim_end_matches('\\').to_owned(),
        executavel.to_string_lossy().into_owned(),
    ))
}

/// A pendência da senha: `--password -` lê a senha temporária de uma linha da entrada padrão, para que ela
/// não fique na linha de comando (o evento 4688 da auditoria, o Sysmon, os EDR). Sem linha, ou com a linha
/// vazia, não há senha.
pub fn ler_senha_da_entrada() -> Option<String> {
    let mut linha = String::new();
    std::io::stdin().read_line(&mut linha).ok()?;
    let senha = linha.trim_end_matches(|c| c == '\r' || c == '\n');
    if senha.is_empty() {
        None
    } else {
        Some(senha.to_owned())
    }
}

/// Alteração 10: `--sessao-windows N` faz o serviço do Remoto atender a sessão N do Windows (a da bandeja
/// que deu o consentimento) a partir da próxima conexão. É a troca que o RustDesk já faz quando o técnico
/// escolhe a sessão na lista (`ipc::Data::UserSid`, a mensagem ao serviço): o serviço reabre o `--server`
/// na sessão N e fica nela enquanto ela existir. Devolve o código de saída: 0 se o serviço passou a atender
/// a sessão N; 1 se não (o agente fica com o padrão do RustDesk, o console).
#[cfg(windows)]
pub fn atender_sessao(valor: Option<&String>) -> i32 {
    let Some(sessao) = valor.and_then(|valor| valor.trim().parse::<u32>().ok()) else {
        println!("Uso: --sessao-windows N (o número da sessão do Windows)");
        return 1;
    };
    // O serviço só aceita a mensagem do SYSTEM (ou de um processo da sessão que ele atende agora).
    if !crate::platform::is_root() {
        println!("Só o SYSTEM (o serviço do agente) indica a sessão.");
        return 1;
    }
    if !crate::platform::is_self_service_running() {
        println!("O serviço {} não está rodando.", NOME_INTERNO);
        return 1;
    }
    // Sem o "share_rdp" (o padrão é ligado), o serviço volta ao console na hora.
    if !crate::platform::is_share_rdp() {
        println!("A troca de sessão está desligada (share_rdp).");
        return 1;
    }
    if !crate::platform::get_available_sessions(false)
        .iter()
        .any(|aberta| aberta.sid == sessao)
    {
        println!("A sessão {} do Windows não está aberta.", sessao);
        return 1;
    }
    match crate::ipc::connect_to_user_session(Some(sessao)) {
        Ok(()) => {
            println!("Done!");
            0
        }
        Err(falha) => {
            println!("{}", falha);
            1
        }
    }
}

const fn contem(texto: &str, trecho: &str) -> bool {
    let (texto, trecho) = (texto.as_bytes(), trecho.as_bytes());
    if trecho.len() > texto.len() {
        return false;
    }
    let mut i = 0;
    while i + trecho.len() <= texto.len() {
        let mut j = 0;
        while j < trecho.len() && minuscula(texto[i + j]) == minuscula(trecho[j]) {
            j += 1;
        }
        if j == trecho.len() {
            return true;
        }
        i += 1;
    }
    false
}

const fn iguais(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn tem_espaco(texto: &str) -> bool {
    let texto = texto.as_bytes();
    let mut i = 0;
    while i < texto.len() {
        if texto[i] == b' ' || texto[i] == b'\t' || texto[i] == b'\r' || texto[i] == b'\n' {
            return true;
        }
        i += 1;
    }
    false
}

const fn minuscula(c: u8) -> u8 {
    if c >= b'A' && c <= b'Z' {
        c + 32
    } else {
        c
    }
}
