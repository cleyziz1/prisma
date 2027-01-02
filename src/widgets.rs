//! Widgets da barra: o catálogo, o que cada um mostra e o que acontece ao clicar.
//! A lista segue a do Solis (github.com/canraenn9/solis), com fontes brasileiras.
use super::*;
use cartoes::Cartao;
use fontes::*;
use pessoal::*;

pub struct Info { pub id: &'static str, pub grupo: usize, pub glifo: &'static str, pub nome: &'static str, pub desc: &'static str, pub bits: u32, pub cartao: Option<Cartao> }
const fn i(id: &'static str, grupo: usize, glifo: &'static str, nome: &'static str, desc: &'static str, bits: u32, cartao: Option<Cartao>) -> Info { Info { id, grupo, glifo, nome, desc, bits, cartao } }

pub const PADRAO: [&str; 4] = ["central", "clima", "cpu", "ram"];
pub const GRUPOS: [(&str, &str); 11] = [("\u{E80F}", "Básico"), ("\u{E823}", "Relógios"), ("\u{E753}", "Clima"), ("\u{E73A}", "Dia a dia"), ("\u{E950}", "Sistema"), ("\u{E9D2}", "Mercado"), ("\u{E789}", "Notícias"), ("\u{E8B7}", "Arquivos"), ("\u{E995}", "Som e tela"), ("\u{E90F}", "Ferramentas"), ("\u{E790}", "Desenhados")];

pub const TODOS: &[Info] = &[
    i("central", 0, "\u{F246}", "Central de widgets", "Relógio, calendário, clima e tarefas", NADA, Some(Cartao::Central)),
    i("separador", 0, "\u{E784}", "Separador", "Linha fina entre dois widgets", NADA, None),
    i("espaco", 0, "\u{E76F}", "Espaço", "Divide os widgets em duas cápsulas", NADA, None),
    i("saudacao", 0, "\u{E76E}", "Saudação", "Bom dia, boa tarde, boa noite", NADA, Some(Cartao::Central)),

    i("segundos", 1, "\u{E916}", "Com segundos", "Hora com os segundos", NADA, Some(Cartao::Relogio)),
    i("ponteiros", 1, "\u{E823}", "De ponteiros", "Relógio analógico pequeno", NADA, Some(Cartao::Relogio)),
    i("folhas", 1, "\u{E823}", "De folhas", "Como o das estações antigas", NADA, Some(Cartao::Relogio)),
    i("extenso", 1, "\u{E8D2}", "Por extenso", "A hora escrita em palavras", NADA, Some(Cartao::Relogio)),
    i("binario", 1, "\u{E81E}", "Binário", "Hora e minuto em luzes", NADA, Some(Cartao::Relogio)),
    i("mundo", 1, "\u{E774}", "Hora mundial", "Role para trocar de cidade", NADA, Some(Cartao::Mundo)),
    i("utc", 1, "\u{E909}", "UTC", "Hora universal", NADA, Some(Cartao::Mundo)),
    i("folhinha", 1, "\u{E787}", "Folhinha", "Dia da semana e do mês", NADA, Some(Cartao::Calendario)),
    i("semana", 1, "\u{E8BF}", "Semana do ano", "O número da semana atual", NADA, Some(Cartao::Calendario)),
    i("dia", 1, "\u{E706}", "Progresso do dia", "Quanto do dia já passou", NADA, Some(Cartao::Sol)),
    i("ano", 1, "\u{E81C}", "Progresso do ano", "Quanto do ano já passou", NADA, Some(Cartao::Ano)),
    i("anonovo", 1, "\u{E7C1}", "Ano novo", "Dias que faltam para a virada", NADA, Some(Cartao::Ano)),
    i("lua", 1, "\u{E708}", "Fase da lua", "Como ela está hoje", NADA, Some(Cartao::Lua)),
    i("cronometro", 1, "\u{E916}", "Cronômetro", "Botão do meio inicia e para", NADA, Some(Cartao::Cronometro)),
    i("alarme", 1, "\u{EA8F}", "Alarme", "Botão do meio liga e desliga", NADA, Some(Cartao::Alarme)),
    i("expediente", 1, "\u{E821}", "Fim do expediente", "Quanto falta para sair", NADA, Some(Cartao::Expediente)),

    i("clima", 2, "\u{E753}", "Clima agora", "Temperatura e tempo", CLIMA, Some(Cartao::Clima)),
    i("amanha", 2, "\u{E753}", "Clima de amanhã", "Máxima e mínima", CLIMA, Some(Cartao::Clima)),
    i("horas", 2, "\u{E9CA}", "Próximas horas", "Previsão de 4 horas", CLIMA, Some(Cartao::Clima)),
    i("chuva", 2, "\u{EB42}", "Chance de chuva", "A maior das próximas horas", CLIMA, Some(Cartao::Clima)),
    i("vento", 2, "\u{EBE6}", "Vento", "Velocidade e direção", CLIMA, Some(Cartao::Clima)),
    i("umidade", 2, "\u{EB42}", "Umidade", "Umidade do ar", CLIMA, Some(Cartao::Clima)),
    i("uv", 2, "\u{E706}", "Índice UV", "O maior de hoje", CLIMA, Some(Cartao::Sol)),
    i("sol", 2, "\u{ED39}", "Nascer e pôr do sol", "O próximo dos dois", CLIMA, Some(Cartao::Sol)),
    i("ar", 2, "\u{E9CA}", "Qualidade do ar", "Índice europeu, menor é melhor", CLIMA, Some(Cartao::Ar)),

    i("tarefa", 3, "\u{E73A}", "Próxima tarefa", "A primeira da lista", NADA, Some(Cartao::Tarefas)),
    i("tarefas", 3, "\u{E9D5}", "Tarefas feitas", "Quantas já terminou", NADA, Some(Cartao::Tarefas)),
    i("tarefas_hoje", 3, "\u{E8BF}", "Tarefas de hoje", "Quantas vencem hoje", NADA, Some(Cartao::Tarefas)),
    i("prazo", 3, "\u{E823}", "Próximo prazo", "A tarefa com data mais perto", NADA, Some(Cartao::Tarefas)),
    i("timer", 3, "\u{E916}", "Timer", "Botão do meio inicia e pausa", NADA, Some(Cartao::Timer)),
    i("pomodoro", 3, "\u{E7BE}", "Pomodoro", "Foco e pausa alternados", NADA, Some(Cartao::Pomodoro)),
    i("habitos", 3, "\u{E8FB}", "Hábitos", "Os que já fez hoje", NADA, Some(Cartao::Habitos)),
    i("pausa", 3, "\u{EC32}", "Pausa", "Avisa após muito tempo seguido", NADA, Some(Cartao::Pausa)),
    i("tempo_tela", 3, "\u{E7F4}", "Tempo de tela", "Uso do PC hoje", NADA, Some(Cartao::Pausa)),
    i("copiado", 3, "\u{E8C8}", "Último copiado", "Clique para ver o histórico", NADA, Some(Cartao::Copias)),
    i("nota", 3, "\u{E70B}", "Notas", "Cadernos que se salvam sozinhos", NADA, Some(Cartao::Notas)),
    i("agua", 3, "\u{EB42}", "Água", "Botão do meio soma um copo", NADA, Some(Cartao::Agua)),
    i("contador", 3, "\u{E8EF}", "Contador", "Role para contar", NADA, Some(Cartao::Contador)),

    i("agenda", 3, "\u{E787}", "Agenda", "O próximo compromisso", NADA, Some(Cartao::Agenda)),
    i("cadernos", 3, "\u{E82D}", "Cadernos", "Notas separadas por assunto", NADA, Some(Cartao::Cadernos)),

    i("ram", 4, "\u{E950}", "Memória", "Quanto está em uso", CPU, Some(Cartao::Sistema)),
    i("cpu", 4, "\u{E9D9}", "Processador", "Quanto está em uso", CPU, Some(Cartao::Sistema)),
    i("gpu", 4, "\u{F211}", "Placa de vídeo", "Quanto está em uso", GPU, Some(Cartao::Sistema)),
    i("grafico", 4, "\u{E9D2}", "Gráfico da CPU", "Últimas leituras", CPU, Some(Cartao::Sistema)),
    i("barras", 4, "\u{E9D9}", "Barras do sistema", "CPU, memória, vídeo e disco", CPU | GPU | DISCOS, Some(Cartao::Sistema)),
    i("campeao", 4, "\u{E7B8}", "Mais memória", "O programa que mais usa", PROCS, Some(Cartao::Processos)),
    i("processos", 4, "\u{E9F5}", "Processos", "Quantos estão abertos", PROCS, Some(Cartao::Processos)),
    i("disco", 4, "\u{EDA2}", "Disco do Windows", "Espaço livre", DISCOS, Some(Cartao::Discos)),
    i("discos", 4, "\u{EDA2}", "Todos os discos", "Espaço livre somado", DISCOS, Some(Cartao::Discos)),
    i("velocidade", 4, "\u{EC05}", "Velocidade da rede", "Download e upload agora", REDE, Some(Cartao::Rede)),
    i("conexao", 4, "\u{E839}", "Conexão", "Nome da rede", LIGACAO, Some(Cartao::Rede)),
    i("ping", 4, "\u{E701}", "Latência", "Ida e volta até a internet", PING, Some(Cartao::Rede)),
    i("ip", 4, "\u{E968}", "IP local", "Endereço deste PC na rede", LIGACAO, Some(Cartao::Rede)),
    i("bateria", 4, "\u{E83F}", "Bateria", "Carga em anel", NADA, None),
    i("ligado", 4, "\u{E7E8}", "Tempo ligado", "Desde a última inicialização", NADA, Some(Cartao::Sistema)),

    i("mercado", 5, "\u{E9D2}", "Mercado", "Todas as cotações juntas", NADA, Some(Cartao::Mercado)),
    i("dolar", 5, "\u{E9D2}", "Dólar", "Em reais", NADA, Some(Cartao::Mercado)),
    i("euro", 5, "\u{E9D2}", "Euro", "Em reais", NADA, Some(Cartao::Mercado)),
    i("libra", 5, "\u{E9D2}", "Libra", "Em reais", NADA, Some(Cartao::Mercado)),
    i("ouro", 5, "\u{E9D2}", "Ouro", "O grama, em reais", NADA, Some(Cartao::Mercado)),
    i("bitcoin", 5, "\u{E9D2}", "Bitcoin", "Em dólares", NADA, Some(Cartao::Mercado)),
    i("ethereum", 5, "\u{E9D2}", "Ethereum", "Em dólares", NADA, Some(Cartao::Mercado)),
    i("ibovespa", 5, "\u{E9D2}", "Ibovespa", "Índice da bolsa brasileira", NADA, Some(Cartao::Mercado)),
    i("acao", 5, "\u{E9D2}", "Ação", "Escolha o código no cartão", NADA, Some(Cartao::Mercado)),
    i("conversor", 5, "\u{E8AB}", "Conversor", "Reais em outras moedas", NADA, Some(Cartao::Conversor)),

    i("noticias", 6, "\u{E789}", "Notícias", "Principais do g1", NADA, Some(Cartao::Noticias(0))),
    i("n_mundo", 6, "\u{E774}", "Mundo", "Internacionais", NADA, Some(Cartao::Noticias(1))),
    i("n_economia", 6, "\u{E8C7}", "Economia", "Dinheiro e negócios", NADA, Some(Cartao::Noticias(2))),
    i("n_tecnologia", 6, "\u{E950}", "Tecnologia", "Internet e inovação", NADA, Some(Cartao::Noticias(3))),
    i("n_esporte", 6, "\u{E805}", "Esporte", "Do ge", NADA, Some(Cartao::Noticias(4))),
    i("n_saude", 6, "\u{E95E}", "Saúde", "Saúde e bem-estar", NADA, Some(Cartao::Noticias(5))),
    i("n_cultura", 6, "\u{E8D6}", "Cultura", "Música, cinema e TV", NADA, Some(Cartao::Noticias(6))),

    i("recente", 7, "\u{E81C}", "Arquivo recente", "O último que você abriu", ARQUIVOS, Some(Cartao::Recentes)),
    i("baixando", 7, "\u{EBD3}", "Baixando", "Downloads em andamento", BAIXANDO, Some(Cartao::Baixando)),
    i("baixado", 7, "\u{E896}", "Último download", "O arquivo que chegou por último", ARQUIVOS, Some(Cartao::Baixados)),
    i("janelas", 7, "\u{E737}", "Janelas abertas", "Quantas são", NADA, None),
    i("explorador", 7, "\u{E8B7}", "Arquivos", "Abre o Explorador", NADA, None),
    i("downloads", 7, "\u{E896}", "Downloads", "Abre a pasta", NADA, None),
    i("documentos", 7, "\u{E8A5}", "Documentos", "Abre a pasta", NADA, None),
    i("imagens", 7, "\u{E8B9}", "Imagens", "Abre a pasta", NADA, None),
    i("capturas", 7, "\u{E91B}", "Capturas de tela", "Abre a pasta", NADA, None),
    i("lixeira", 7, "\u{E74D}", "Lixeira", "Quantos itens há nela", LIXO, None),
    i("prateleira", 7, "\u{E8E5}", "Prateleira", "Arquivos soltos na barra, à mão", NADA, Some(Cartao::Prateleira)),
    i("mesa", 7, "\u{E7F4}", "Área de trabalho", "Mostra e volta", NADA, None),
    i("visao", 7, "\u{E7C4}", "Visão de tarefas", "Todas as janelas lado a lado", NADA, None),
    i("gerenciador", 7, "\u{E9D9}", "Gerenciador", "Abre o Gerenciador de Tarefas", NADA, None),

    i("volume", 8, "\u{E995}", "Volume", "Role para mudar, clique silencia", NADA, None),
    i("microfone", 8, "\u{E720}", "Microfone", "Clique silencia", NADA, None),
    i("brilho", 8, "\u{E706}", "Brilho", "Role para mudar", BRILHO, None),
    i("escuro", 8, "\u{E708}", "Modo escuro", "Alterna o tema do Windows", NADA, None),
    i("controles", 8, "\u{E768}", "Tocar e pausar", "Role para trocar de faixa", NADA, None),
    i("letra", 8, "\u{E90B}", "Letra", "Dos seus arquivos .lrc", NADA, Some(Cartao::Letra)),

    i("ajustes", 9, "\u{E713}", "Configurações", "Abre as do Windows", NADA, None),
    i("avisos", 9, "\u{E91C}", "Notificações", "Abre a central do Windows", NADA, None),
    i("bloquear", 9, "\u{E72E}", "Bloquear", "Bloqueia o computador", NADA, None),
    i("recorte", 9, "\u{E8C6}", "Captura", "Recorta um pedaço da tela", NADA, None),
    i("calculadora", 9, "\u{E8EF}", "Calculadora", "Conta e guarda as últimas", NADA, Some(Cartao::Calculadora)),
    i("atalhos", 9, "\u{E765}", "Atalhos", "Todas as teclas do Prisma", NADA, Some(Cartao::Atalhos)),
    i("transferencia", 9, "\u{E77F}", "Copiados", "Histórico do que você copiou", NADA, Some(Cartao::Copias)),
    i("emoji", 9, "\u{E76E}", "Emoji", "Abre o painel de emojis", NADA, None),
    i("senha", 9, "\u{E8D7}", "Gerar senha", "Copia uma senha de 16 letras", NADA, None),
    i("dado", 9, "\u{F158}", "Dado", "Clique para jogar", NADA, None),
    i("moeda", 9, "\u{E8C7}", "Cara ou coroa", "Clique para jogar", NADA, None),
    i("decidir", 9, "\u{E897}", "Sim ou não", "Para quando não souber", NADA, None),
    i("organizar", 9, "\u{F5EF}", "Organizar janelas", "Botão do meio desfaz", NADA, None),

    i("frase", 0, "\u{E8D2}", "Seu texto", "Uma frase sua na barra", NADA, Some(Cartao::Frase)),
    i("acordado", 9, "\u{EC32}", "Manter acordado", "A tela não apaga enquanto ligado", NADA, None),
    i("texto_tela", 9, "\u{E8D2}", "Texto da tela", "Copia o texto de uma imagem", NADA, None),
    i("contagotas", 9, "\u{EF3C}", "Conta-gotas", "Copia a cor de um ponto da tela", NADA, None),
    i("roda", 9, "\u{E809}", "Roda de janelas", "Encaixa a janela em uso", NADA, None),

    i("espacos", 0, "\u{E737}", "Espaços", "Seus apps, cada um no lugar", NADA, Some(Cartao::Espacos)),

    i("segmentos", 10, "\u{E823}", "De segmentos", "Como o de um rádio-relógio", NADA, Some(Cartao::Relogio)),
    i("cidades", 10, "\u{E774}", "Três cidades", "Role para trocar as cidades", NADA, Some(Cartao::Mundo)),
    i("sete_dias", 10, "\u{E787}", "Os sete dias", "A semana, com hoje em destaque", NADA, Some(Cartao::Calendario)),
    i("data_inteira", 10, "\u{E787}", "Data em duas linhas", "Dia da semana e a data", NADA, Some(Cartao::Calendario)),
    i("pontos_dia", 10, "\u{E706}", "O dia em pontos", "Um ponto por hora", NADA, Some(Cartao::Sol)),
    i("pontos_mes", 10, "\u{E81C}", "O mês em pontos", "Um ponto por dia", NADA, Some(Cartao::Calendario)),
    i("pontos_ano", 10, "\u{E81C}", "O ano em pontos", "Um ponto por semana", NADA, Some(Cartao::Ano)),
    i("linha_dia", 10, "\u{E7F4}", "Linha do dia", "Quanto usou o PC em cada hora", NADA, Some(Cartao::Pausa)),
    i("previsao", 10, "\u{E753}", "Próximos três dias", "Máxima e mínima de cada um", CLIMA, Some(Cartao::Clima)),
    i("arco_sol", 10, "\u{ED39}", "Arco do sol", "Onde ele está agora", CLIMA, Some(Cartao::Sol)),
    i("medidores", 10, "\u{E9D9}", "Medidores", "CPU e memória em meia-lua", CPU, Some(Cartao::Sistema)),
    i("trafego", 10, "\u{EC05}", "Gráfico da rede", "O que está chegando", REDE, Some(Cartao::Rede)),
    i("bateria_onda", 10, "\u{E83F}", "Bateria líquida", "Enche e esvazia com a carga", NADA, None),
    i("bateria_pontos", 10, "\u{E83F}", "Bateria em pontos", "Cada ponto vale 5%", NADA, None),
    i("bateria_nucleo", 10, "\u{E83F}", "Bateria em núcleo", "Brilha no centro de um anel", NADA, None),
    i("bateria_ponteiro", 10, "\u{E83F}", "Bateria de ponteiro", "Como o marcador do carro", NADA, None),
    i("barra_volume", 10, "\u{E995}", "Barra de volume", "Role para mudar, clique silencia", NADA, None),
    i("faixa", 10, "\u{E768}", "Anel da música", "Quanto já tocou; clique pausa", NADA, None),

    i("clima_mais", 2, "\u{E753}", "Clima completo", "Máxima, mínima e vento", CLIMA, Some(Cartao::Clima)),
    i("campeao_cpu", 4, "\u{E9D9}", "Mais processador", "O programa que mais ocupa", GASTO, Some(Cartao::Sistema)),
    i("solana", 5, "\u{E9D2}", "Solana", "Em dólares", NADA, Some(Cartao::Mercado)),
    i("sp500", 5, "\u{E9D2}", "S&P 500", "As 500 maiores dos EUA", NADA, Some(Cartao::Mercado)),
    i("nasdaq", 5, "\u{E9D2}", "Nasdaq", "As de tecnologia dos EUA", NADA, Some(Cartao::Mercado)),
    i("github", 3, "\u{E734}", "GitHub", "Estrelas e seguidores de um perfil", NADA, Some(Cartao::Github)),
    i("idioma_teclado", 8, "\u{E775}", "Idioma do teclado", "Clique para trocar", NADA, None),
    i("teclado_tela", 8, "\u{E765}", "Teclado na tela", "Abre o do Windows", NADA, None),
    i("qr", 9, "\u{ED14}", "QR code", "De um texto ou do que copiou", NADA, Some(Cartao::Qr)),
];

pub fn existe(id: &str) -> Option<&'static str> { TODOS.iter().find(|w| w.id == id.trim()).map(|w| w.id) }
pub fn info(id: &str) -> &'static Info { TODOS.iter().find(|w| w.id == id).unwrap_or(&TODOS[0]) }

/// Nome, símbolo no Yahoo Finanças e se o preço é em reais.
pub const ATIVOS: [(&str, &str, &str); 10] = [("dolar", "USDBRL=X", "Dólar"), ("euro", "EURBRL=X", "Euro"), ("libra", "GBPBRL=X", "Libra"), ("ouro", "GC=F", "Ouro (g)"), ("bitcoin", "BTC-USD", "Bitcoin"), ("ethereum", "ETH-USD", "Ethereum"), ("ibovespa", "^BVSP", "Ibovespa"), ("solana", "SOL-USD", "Solana"), ("sp500", "^GSPC", "S&P 500"), ("nasdaq", "^IXIC", "Nasdaq")];
const EDITORIA: [&str; 7] = ["noticias", "n_mundo", "n_economia", "n_tecnologia", "n_esporte", "n_saude", "n_cultura"];

#[derive(Clone, Default, PartialEq, Debug)]
pub enum Peca { #[default] Icone, Nenhuma, Anel(f32), Ponteiros(u16, u16), Folhas, Binario(u16, u16), Barras([f32; 4]), Grafico(Vec<f32>), Horas(Vec<(String, u32, i32)>), Folhinha, Lua(f32), Linha, Espaco, Emoji(&'static str), Central, Arte(arte::Arte) }

/// O que um widget mostra na barra agora.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Bloco { pub peca: Peca, pub glifo: &'static str, pub texto: String, pub sub: String, pub minimo: &'static str, pub alerta: bool, pub ligado: bool, pub sobe: Option<bool> }

#[derive(Default)]
pub struct Tempos {
    pub timer: Contagem, pub pomo: Contagem, pub pausa: bool, pub crono: Duration, pub crono_desde: Option<Instant>,
    pub acordado: bool, segundo: u16, minuto_alarme: String, pub seguido: u32, avisou_pausa: bool,
}
impl Tempos {
    /// Em números, para a versão nova continuar daqui.
    pub fn levar(&self) -> String {
        let c = |c: &Contagem| format!("{} {} {}", c.anda() as u8, c.resta().as_millis(), c.total.as_millis());
        let crono = self.crono + self.crono_desde.map_or(Duration::ZERO, |d| d.elapsed());
        format!("{} {} {} {} {} {} {} {}", c(&self.timer), c(&self.pomo), self.pausa as u8, crono.as_millis(), self.crono_desde.is_some() as u8, self.acordado as u8, self.seguido, self.avisou_pausa as u8)
    }
    /// `passou` é o tempo gasto na troca: só o que estava andando o perde.
    pub fn trazer(&mut self, s: &str, passou: Duration) {
        let v: Vec<u64> = s.split(' ').filter_map(|x| x.parse().ok()).collect();
        let [ta, tr, tt, pa, pr, pt, pausa, crono, andando, acordado, seguido, avisou] = v[..] else { return };
        let ms = Duration::from_millis;
        let c = |anda: u64, resta: u64, total: u64| if anda == 1 { Contagem { fim: Some(Instant::now() + ms(resta).saturating_sub(passou)), resta: ms(resta), total: ms(total) } } else { Contagem { fim: None, resta: ms(resta), total: ms(total) } };
        (self.timer, self.pomo, self.pausa) = (c(ta, tr, tt), c(pa, pr, pt), pausa == 1);
        self.crono = ms(crono) + if andando == 1 { passou } else { Duration::ZERO };
        self.crono_desde = (andando == 1).then(Instant::now);
        (self.acordado, self.seguido, self.avisou_pausa) = (acordado == 1, seguido as u32, avisou == 1);
    }
}
/// Contagem regressiva que pode ser pausada.
#[derive(Default)]
pub struct Contagem { fim: Option<Instant>, resta: Duration, pub total: Duration }
impl Contagem {
    pub fn resta(&self) -> Duration { self.fim.map_or(self.resta, |f| f.saturating_duration_since(Instant::now())) }
    pub fn anda(&self) -> bool { self.fim.is_some() }
    pub fn preparar(&mut self, d: Duration) { *self = Contagem { fim: None, resta: d, total: d }; }
    pub fn alternar(&mut self) { match self.fim { Some(_) => { self.resta = self.resta(); self.fim = None; } None => self.fim = Some(Instant::now() + self.resta) } }
    pub fn parte(&self) -> f32 { self.resta().as_secs_f32() / self.total.as_secs_f32().max(1.0) }
    fn acabou(&self) -> bool { self.fim.is_some_and(|f| Instant::now() >= f) }
}

/// Pergunta que fica na ilha até você responder ou o tempo acabar.
#[derive(Clone)]
pub struct Pergunta { pub glifo: &'static str, pub texto: String, pub ops: Vec<(&'static str, Acao)>, pub dura: Duration, pub ate: Option<Instant> }
impl Pergunta {
    pub fn nova(glifo: &'static str, texto: String, seg: u64, ops: &[(&'static str, Acao)]) -> Pergunta { Pergunta { glifo, texto, ops: ops.to_vec(), dura: Duration::from_secs(seg), ate: None } }
}
pub fn tocar_alarme() {
    use windows::Win32::Media::Audio::*;
    unsafe { let _ = PlaySoundW(w!("Notification.Looping.Alarm"), None, SND_ALIAS | SND_ASYNC | SND_NODEFAULT); }
}
pub fn parar_alarme() { unsafe { let _ = windows::Win32::Media::Audio::PlaySoundW(None, None, Default::default()); } }

/// O que os cartões de cadernos, agenda e letra e o código recebido precisam lembrar.
#[derive(Default)]
pub struct Extra { pub cad: usize, pub pag: usize, pub nomeando: bool, pub apagar: Option<(bool, i32)>, pub dia: i32, pub codigo: Option<String>, pub codigo_de: avisos::Notif, pub copias: Vec<copias::Copia>, pub rola_copias: f32, pub prat: Vec<(String, bool)>, pub rola_prat: f32, pub rola_som: f32, pub letra: Vec<(f64, String)>, pub nao_vistos: usize, pub rola_avisos: f32, pub rola_midia: f32, pub aba_midia: usize,
    /// Grupo da barra aberto, se está em edição, o programa que vai entrar em um; o texto a arrumar; e os downloads soltos.
    pub pasta: String, pub pasta_edita: bool, pub pasta_de: Option<pastas::Membro>, pub arruma: String, pub organiza: Vec<(std::path::PathBuf, usize)>, pub livre_ate: Option<Instant> }

pub struct Widgets {
    pub pergunta: Option<Pergunta>, pub adiar: String, pub x: Extra,
    pub p: Pessoal, pub f: Fontes, pub l: Leitura, pub t: Tempos, pub sorte: HashMap<&'static str, String>, pub copiado: String, pub copia_n: u32,
    pub campo: String, pub caixa: campo::Campo, pub editando: bool, pub erro: bool, pub mes: i32, pub noticia: usize, resumo: String, pub cabem: usize, giro: HashMap<&'static str, usize>, pub recado: (&'static str, String), pub grupo: usize,
}
impl Widgets {
    pub fn resumo_limpo(&mut self) { self.resumo.clear(); }
    pub fn novo(f: Fontes) -> Widgets {
        let p = Pessoal::ler();
        let mut t = Tempos::default();
        t.timer.preparar(Duration::from_secs(60 * p.n("timer", 10) as u64));
        t.pomo.preparar(Duration::from_secs(60 * p.n("foco", 25) as u64));
        Widgets { pergunta: None, adiar: String::new(), x: Extra::default(), p, f, l: Default::default(), t, sorte: Default::default(), copiado: String::new(), copia_n: 0, campo: String::new(), caixa: Default::default(), editando: false, erro: false, mes: 0, noticia: 0, resumo: String::new(), cabem: 0, giro: Default::default(), recado: ("", String::new()), grupo: 0 }
    }
}

/// Número com vírgula decimal e ponto de milhar.
pub fn br(v: f64, casas: usize) -> String {
    let s = format!("{:.casas$}", v.abs());
    let (i, d) = s.split_once('.').unwrap_or((&s, ""));
    let (milhar, decimal) = if ingles() { (',', ".") } else { ('.', ",") };
    let mut r = String::new();
    for (k, c) in i.chars().enumerate() { if k > 0 && (i.len() - k).is_multiple_of(3) { r.push(milhar); } r.push(c); }
    format!("{}{r}{}{d}", if v < 0.0 { "-" } else { "" }, if casas > 0 { decimal } else { "" })
}
pub fn tamanho(b: f64) -> String {
    let (v, u) = if b >= 1e12 { (b / 1099511627776.0, "TB") } else if b >= 1e9 { (b / 1073741824.0, "GB") } else if b >= 1e6 { (b / 1048576.0, "MB") } else { (b / 1024.0, "KB") };
    format!("{} {u}", br(v, if v < 10.0 && u != "KB" { 1 } else { 0 }))
}
pub fn duracao(min: u64) -> String { if min >= 1440 { format!("{}d {}h", min / 1440, min / 60 % 24) } else if min >= 60 { format!("{}h {:02}min", min / 60, min % 60) } else { format!("{min} min") } }
pub fn hm(min: i64) -> String { format!("{:02}:{:02}", min / 60 % 24, min % 60) }
pub fn relogio_de(d: Duration) -> String { tempo(d.as_secs_f64().ceil()) }
pub fn pct(v: f32) -> String { format!("{}%", (v * 100.0).round()) }
fn cortar(s: &str, n: usize) -> String { let s = s.split_whitespace().collect::<Vec<_>>().join(" "); if s.chars().count() > n { s.chars().take(n).collect::<String>().trim_end().to_string() + "…" } else { s } }

/// Desenho e nome do tempo pelo código internacional.
pub fn ceu(cod: i32, dia: bool) -> (&'static str, &'static str) {
    match cod {
        0 => (if dia { "☀️" } else { "🌙" }, if dia { "Ensolarado" } else { "Céu limpo" }),
        1 => (if dia { "🌤️" } else { "🌙" }, "Quase limpo"),
        2 => (if dia { "⛅" } else { "☁️" }, "Parcialmente nublado"),
        3 => ("☁️", "Nublado"), 45..=48 => ("☁️", "Neblina"), 51..=57 => ("🌦️", "Garoa"), 61..=67 => ("🌧️", "Chuva"),
        71..=77 | 85..=86 => ("🌨️", "Neve"), 80..=82 => ("🌦️", "Pancadas de chuva"), 95.. => ("⛈️", "Trovoadas"), _ => ("☁️", "Nublado"),
    }
}
pub fn nome_ar(v: f32) -> &'static str { match v as i32 { ..=20 => "ótimo", 21..=40 => "bom", 41..=60 => "moderado", 61..=80 => "ruim", _ => "muito ruim" } }
pub fn nome_uv(v: f32) -> &'static str { match v.round() as i32 { ..=2 => "baixo", 3..=5 => "moderado", 6..=7 => "alto", 8..=10 => "muito alto", _ => "extremo" } }
pub fn rumo(g: f32) -> &'static str { ["N", "NE", "L", "SE", "S", "SO", "O", "NO"][((g / 45.0).round() as usize) % 8] }

/// Cidades e a chave de fuso do Windows, que já conhece o horário de verão.
pub const CIDADES: [(&str, &str); 10] = [("Nova York", "Eastern Standard Time"), ("Los Angeles", "Pacific Standard Time"), ("Lisboa", "GMT Standard Time"), ("Londres", "GMT Standard Time"), ("Paris", "Romance Standard Time"),
    ("Dubai", "Arabian Standard Time"), ("Nova Délhi", "India Standard Time"), ("Pequim", "China Standard Time"), ("Tóquio", "Tokyo Standard Time"), ("Sydney", "AUS Eastern Standard Time")];
pub fn hora_em(k: usize) -> (u16, u16, u16) {
    use windows::Win32::System::SystemInformation::GetSystemTime;
    use windows::Win32::System::Time::*;
    static FUSOS: std::sync::LazyLock<HashMap<String, DYNAMIC_TIME_ZONE_INFORMATION>> = std::sync::LazyLock::new(|| {
        let mut m = HashMap::new();
        for i in 0.. {
            let mut z = DYNAMIC_TIME_ZONE_INFORMATION::default();
            if unsafe { EnumDynamicTimeZoneInformation(i, &mut z) } != 0 { break; }
            let n = z.TimeZoneKeyName.iter().position(|c| *c == 0).unwrap_or(0);
            m.insert(String::from_utf16_lossy(&z.TimeZoneKeyName[..n]), z);
        }
        m
    });
    let u = unsafe { GetSystemTime() };
    let mut t = u;
    if let Some(z) = FUSOS.get(CIDADES[k % CIDADES.len()].1) { unsafe { let _ = SystemTimeToTzSpecificLocalTimeEx(Some(z), &u, &mut t); } }
    (t.wHour, t.wMinute, t.wDay)
}

/// Sorteio de 0 a `n`-1 sem favorecer nenhum valor.
fn sortear(n: u8) -> u8 {
    use windows::Win32::Security::Cryptography::*;
    loop {
        let mut b = [0u8];
        if unsafe { BCryptGenRandom(None, &mut b, BCRYPT_USE_SYSTEM_PREFERRED_RNG) }.is_err() { return 0; }
        if b[0] < 255 / n * n { return b[0] % n; }
    }
}

// ---------- Área de transferência ----------

mod copia {
    use windows::Win32::Foundation::*;
    use windows::Win32::System::DataExchange::*;
    use windows::Win32::System::Memory::*;
    use windows::core::w;
    const TEXTO: u32 = 13; // CF_UNICODETEXT
    pub fn numero() -> u32 { unsafe { GetClipboardSequenceNumber() } }
    pub fn ler(respeitar: bool) -> Option<String> {
        unsafe {
            let proibe = RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory"));
            // Gerenciadores de senha marcam o que não deve ser mostrado por outros programas.
            if respeitar && IsClipboardFormatAvailable(RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing"))).is_ok() { return None; }
            OpenClipboard(None).ok()?;
            // A outra marca é um número: zero quer dizer "não guarde".
            if respeitar && IsClipboardFormatAvailable(proibe).is_ok() && GetClipboardData(proibe).ok().is_some_and(|h| { let g = HGLOBAL(h.0); let p = GlobalLock(g) as *const u32; let zero = !p.is_null() && GlobalSize(g) >= 4 && *p == 0; let _ = GlobalUnlock(g); zero }) { let _ = CloseClipboard(); return None; }
            let r = GetClipboardData(TEXTO).ok().and_then(|h| {
                let g = HGLOBAL(h.0);
                let p = GlobalLock(g) as *const u16;
                if p.is_null() { return None; }
                let max = (GlobalSize(g) / 2).min(20_000);
                let v = std::slice::from_raw_parts(p, max);
                let s = String::from_utf16_lossy(&v[..v.iter().position(|c| *c == 0).unwrap_or(max)]);
                let _ = GlobalUnlock(g);
                Some(s)
            });
            let _ = CloseClipboard();
            r
        }
    }
    /// Copia um texto que não deve ir para o histórico nem para a nuvem.
    pub fn segredo(s: &str) -> bool { por(s, true) }
    pub fn texto(s: &str) -> bool { por(s, false) }
    fn por(s: &str, secreto: bool) -> bool {
        unsafe {
            let bloco = |b: &[u8]| { let g = GlobalAlloc(GMEM_MOVEABLE, b.len()).ok()?; let p = GlobalLock(g) as *mut u8; if p.is_null() { return None; } p.copy_from(b.as_ptr(), b.len()); let _ = GlobalUnlock(g); Some(HANDLE(g.0)) };
            if OpenClipboard(None).is_err() { return false; }
            let _ = EmptyClipboard();
            let u: Vec<u8> = s.encode_utf16().chain([0]).flat_map(|c| c.to_ne_bytes()).collect();
            let ok = bloco(&u).is_some_and(|h| SetClipboardData(TEXTO, Some(h)).is_ok());
            if secreto { for nome in [w!("ExcludeClipboardContentFromMonitorProcessing"), w!("CanIncludeInClipboardHistory"), w!("CanUploadToCloudClipboard")] {
                if let Some(h) = bloco(&[0; 4]) { let _ = SetClipboardData(RegisterClipboardFormatW(nome), Some(h)); }
            } }
            let _ = CloseClipboard();
            ok
        }
    }
}
pub fn colado() -> Option<String> { copia::ler(false) }
pub fn numero_copia() -> u32 { copia::numero() }
pub fn copiar(s: &str) -> bool { copia::texto(s) }
pub fn copiar_segredo(s: &str) -> bool { copia::segredo(s) }

impl App {
    /// Cor própria de cada widget, legível no tema atual.
    pub fn matiz(&self, id: &str) -> Cor {
        let n = TODOS.iter().position(|w| w.id == id).unwrap_or(0);
        const H: [f32; 11] = [255.0, 225.0, 200.0, 85.0, 160.0, 140.0, 15.0, 265.0, 320.0, 190.0, 205.0];
        self.cor_h(H[TODOS[n].grupo] + (n % 6) as f32 * 13.0)
    }
    pub fn cor_h(&self, h: f32) -> Cor { let c = self.tela.tema_atual().claro; temas::hsl(h / 360.0, if c { 0.62 } else { 0.72 }, if c { 0.40 } else { 0.70 }) }

    pub fn simbolo_acao(&self) -> String { let s = self.wd.p.s("acao"); if s.is_empty() { "PETR4.SA".into() } else { s } }
    /// Preço já na moeda mostrada: o grama do ouro é calculado a partir da onça em dólar.
    pub fn preco(&self, id: &str) -> Option<Cota> {
        let s = if id == "acao" { self.simbolo_acao() } else { ATIVOS.iter().find(|a| a.0 == id)?.1.to_string() };
        let mut c = self.wd.l.cotas.get(&s)?.clone();
        if id == "ouro" {
            let d = self.wd.l.cotas.get("USDBRL=X")?;
            (c.preco, c.antes) = (c.preco * d.preco / 31.1034768, c.antes * d.antes / 31.1034768);
        }
        Some(c)
    }
    pub fn preco_txt(id: &str, v: f64) -> String {
        match id { "bitcoin" | "ethereum" => format!("US$ {}", br(v, 0)), "solana" => format!("US$ {}", br(v, 2)), "ibovespa" | "sp500" | "nasdaq" => br(v, 0), "ouro" => format!("R$ {}", br(v, 2)), "acao" => br(v, 2), _ => format!("R$ {}", br(v, if v < 10.0 { 3 } else { 2 })) }
    }

    pub fn bloco(&self, id: &str) -> Bloco {
        if let Some(b) = self.bloco_arte(id) { return b; }
        let w = info(id);
        let g = w.glifo;
        let (l, p, tp) = (&self.wd.l, &self.wd.p, &self.wd.t);
        let t = agora();
        let hoje = Data::hoje();
        let min = t.wHour as i64 * 60 + t.wMinute as i64;
        let so = |texto: String, sub: &str| Bloco { peca: Peca::Nenhuma, texto, sub: tr(sub).into(), ..Default::default() };
        let ic = |texto: String, sub: &str| Bloco { glifo: g, texto, sub: tr(sub).into(), ..Default::default() };
        let anel = |v: f32, texto: String, sub: &str| Bloco { peca: Peca::Anel(v), glifo: g, texto, sub: tr(sub).into(), ..Default::default() };
        let uso = |v: f32, sub: &str| Bloco { minimo: "00%", alerta: v >= 0.9, ..anel(v, pct(v), sub) };
        let botao = Bloco { glifo: g, ..Default::default() };
        let espera = || ic("…".into(), "");
        match id {
            "central" => Bloco { peca: Peca::Central, ..Default::default() },
            "separador" => Bloco { peca: Peca::Linha, ..Default::default() },
            "espaco" => Bloco { peca: Peca::Espaco, ..Default::default() },
            "saudacao" => so(tr(saudacao(t.wHour)).into(), ""),
            "segundos" => Bloco { minimo: "00:00:00", ..so(format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond), "") },
            "ponteiros" => Bloco { peca: Peca::Ponteiros(t.wHour, t.wMinute), ..Default::default() },
            "folhas" => Bloco { peca: Peca::Folhas, texto: format!("{:02}{:02}", t.wHour, t.wMinute), ..Default::default() },
            "extenso" => so(por_extenso(t.wHour, t.wMinute), ""),
            "binario" => Bloco { peca: Peca::Binario(t.wHour, t.wMinute), ..Default::default() },
            "mundo" => { let k = p.n("cidade_mundo", 0) as usize; let (h, m, _) = hora_em(k); so(format!("{h:02}:{m:02}"), CIDADES[k % CIDADES.len()].0) }
            "utc" => { let u = unsafe { windows::Win32::System::SystemInformation::GetSystemTime() }; so(format!("{:02}:{:02}", u.wHour, u.wMinute), "UTC") }
            "folhinha" => Bloco { peca: Peca::Folhinha, texto: hoje.d.to_string(), sub: tr(SEMANA[hoje.semana()]).chars().take(3).collect::<String>().to_uppercase(), ..Default::default() },
            "semana" => if ingles() { so(format!("Week {}", hoje.numero_semana()), "") } else { so(format!("{}ª", hoje.numero_semana()), "semana") },
            "dia" => { let v = min as f32 / 1440.0; Bloco { minimo: "00%", ..anel(v, pct(v), "do dia") } }
            "ano" => { let v = hoje.do_ano() as f32 / hoje.total_do_ano() as f32; Bloco { minimo: "00%", ..anel(v, pct(v), &f!("de {}", "of {}", hoje.a)) } }
            "anonovo" => { let n = hoje.total_do_ano() - hoje.do_ano() + 1; ic(format!("{n} {}", tr(if n == 1 { "dia" } else { "dias" })), &f!("para {}", "until {}", hoje.a + 1)) }
            "lua" => { let f = lua(hoje.dias() as f64 + t.wHour as f64 / 24.0); Bloco { peca: Peca::Lua(f as f32), texto: tr(nome_lua(f)).into(), ..Default::default() } }
            "cronometro" => Bloco { ligado: tp.crono_desde.is_some(), minimo: "0:00", ..ic(tempo(self.cronometro().as_secs_f64()), "") },
            "alarme" => { let on = p.n("alarme_ligado", 0) == 1; Bloco { ligado: on, ..ic(hm(p.n("alarme", 420)), if on { "" } else { "desligado" }) } }
            "expediente" => { let f = p.n("expediente", 1080) - min; ic(if f > 0 { duracao(f as u64) } else { tr("Encerrado").into() }, if f > 0 { "para sair" } else { "" }) }

            "clima" | "amanha" | "horas" | "chuva" | "vento" | "umidade" | "uv" | "sol" | "ar" => {
                if p.lugar().is_none() { return ic(tr("Escolher cidade").into(), ""); }
                let Some(c) = &l.clima else { return espera() };
                match id {
                    "clima" => { let (e, n) = ceu(c.codigo, c.dia); Bloco { peca: Peca::Emoji(e), texto: format!("{}°", c.temp.round()), sub: tr(n).into(), ..Default::default() } }
                    "amanha" => c.dias.get(1).map_or_else(espera, |d| Bloco { peca: Peca::Emoji(ceu(d.codigo, true).0), texto: format!("{}° / {}°", d.max.round(), d.min.round()), sub: tr("amanhã").into(), ..Default::default() }),
                    "horas" => Bloco { peca: Peca::Horas(c.horas.iter().skip(1).take(4).map(|h| (ceu(h.codigo, h.dia).0.to_string(), h.hora, h.temp.round() as i32)).collect()), ..Default::default() },
                    "chuva" => { let v = c.horas.iter().map(|h| h.chuva).fold(0.0, f32::max) / 100.0; anel(v, pct(v), "chuva") }
                    "vento" => ic(format!("{} km/h", c.vento.round()), rumo(c.direcao)),
                    "umidade" => anel(c.umidade / 100.0, pct(c.umidade / 100.0), "umidade"),
                    "uv" => { let v = c.dias.first().map_or(0.0, |d| d.uv); Bloco { alerta: v >= 8.0, ..ic(format!("UV {}", v.round()), nome_uv(v)) } }
                    "sol" => c.dias.first().map_or_else(espera, |d| {
                        let m = min as u32;
                        let (h, s) = if m < d.nasce { (d.nasce, "nascer") } else if m < d.poe { (d.poe, "pôr do sol") } else { (c.dias.get(1).map_or(d.nasce, |d| d.nasce), "nascer") };
                        Bloco { peca: Peca::Emoji(if s == "nascer" { "🌅" } else { "🌇" }), texto: hm(h as i64), sub: tr(s).into(), ..Default::default() }
                    }),
                    _ => c.ar.map_or_else(|| ic(tr("sem dados").into(), ""), |a| Bloco { alerta: a.0 > 80.0, ..ic(f!("Ar {}", "AQI {}", a.0.round()), nome_ar(a.0)) }),
                }
            }

            "tarefa" => match p.tarefas().iter().find(|t| !t.feita) { Some(t) => ic(cortar(&t.texto, 24), &t.data.map(|d| d.quando()).unwrap_or_default()), None => ic(tr("Sem tarefas").into(), "") },
            "tarefas" => { let v = p.tarefas(); let f = v.iter().filter(|t| t.feita).count(); anel(f as f32 / v.len().max(1) as f32, format!("{f}/{}", v.len()), "") }
            "tarefas_hoje" => { let n = p.tarefas().iter().filter(|t| !t.feita && t.data.is_some_and(|d| d.dias() <= hoje.dias())).count(); ic(n.to_string(), "para hoje") }
            "prazo" => match p.tarefas().into_iter().filter(|t| !t.feita).filter_map(|t| Some((t.data?, t.texto))).min_by_key(|x| x.0.dias()) { Some((d, s)) => Bloco { alerta: d.dias() <= hoje.dias(), ..ic(cortar(&s, 20), &d.quando()) }, None => ic(tr("Sem prazos").into(), "") },
            "timer" => Bloco { ligado: tp.timer.anda(), minimo: "00:00", ..anel(tp.timer.parte(), relogio_de(tp.timer.resta()), "") },
            "pomodoro" => Bloco { ligado: tp.pomo.anda(), minimo: "00:00", ..anel(tp.pomo.parte(), relogio_de(tp.pomo.resta()), if tp.pausa { "pausa" } else { "foco" }) },
            "habitos" => { let h = p.habitos(); let f = h.iter().filter(|x| x.1).count(); if h.is_empty() { ic(tr("Criar hábito").into(), "") } else { anel(f as f32 / h.len() as f32, format!("{f}/{}", h.len()), "hábitos") } }
            "pausa" => { let lim = p.n("limite_pausa", 50); let v = tp.seguido as f32 / 60.0 / lim as f32; Bloco { alerta: v >= 1.0, ..anel(v.min(1.0), format!("{} min", tp.seguido / 60), "seguidos") } }
            "tempo_tela" => ic(duracao(p.hoje("tela") as u64), "hoje"),
            "copiado" => ic(if self.wd.copiado.is_empty() { tr("Nada copiado").into() } else { cortar(&self.wd.copiado, 22) }, ""),
            "nota" => ic(cortar(self.nt.lista.first().map_or(tr("Escrever nota"), |n| &n.titulo), 22), ""),
            "baixando" => match l.baixando.first() {
                Some(b) => { let s = format!("{}/s", tamanho(b.vel)); match b.parte() { Some(f) => anel(f, pct(f), &s), None => ic(tamanho(b.tem as f64), &s) } }
                None => ic(tr("Nada baixando").into(), ""),
            },
            "agua" => { let (n, m) = (p.hoje("agua"), p.n("meta_agua", 8)); Bloco { ligado: n >= m, ..anel(n as f32 / m.max(1) as f32, format!("{n}/{m}"), "copos") } }
            "contador" => ic(p.n("contador", 0).to_string(), ""),

            "ram" => uso(l.ram.0 as f32 / l.ram.1.max(1) as f32, "RAM"),
            "cpu" => uso(l.cpu, "CPU"),
            "gpu" => l.gpu.map_or_else(|| ic(tr("sem dados").into(), ""), |v| uso(v, "GPU")),
            "grafico" => Bloco { peca: Peca::Grafico(l.hist.clone()), texto: pct(l.cpu), minimo: "00%", ..Default::default() },
            "barras" => { let d = l.discos.iter().find(|d| d.0 == 'C').map_or(0.0, |d| 1.0 - d.1 as f32 / d.2.max(1) as f32); Bloco { peca: Peca::Barras([l.cpu, l.ram.0 as f32 / l.ram.1.max(1) as f32, l.gpu.unwrap_or(0.0), d]), ..Default::default() } }
            "campeao" => l.procs.first().map_or_else(espera, |x| ic(cortar(&x.0, 16), &tamanho(x.1 as f64))),
            "campeao_cpu" => l.gasto.first().map_or_else(espera, |x| ic(cortar(&x.0, 16), &pct(x.1))),
            "github" => match &l.github {
                _ if p.s("github").is_empty() => ic(tr("Escolher perfil").into(), ""),
                Some(x) if x.nome.eq_ignore_ascii_case(&p.s("github")) => Bloco { peca: Peca::Icone, glifo: "\u{E735}", texto: br(x.estrelas as f64, 0), sub: f!("{} seguidores", "{} followers", br(x.seguidores as f64, 0)), ..Default::default() },
                _ => espera(),
            },
            "processos" => ic(l.n_procs.to_string(), "processos"),
            "disco" => l.discos.iter().find(|d| d.0 == 'C').map_or_else(espera, |d| { let v = 1.0 - d.1 as f32 / d.2.max(1) as f32; Bloco { alerta: v >= 0.9, ..anel(v, tamanho(d.1 as f64), "livres") } }),
            "discos" => ic(tamanho(l.discos.iter().map(|d| d.1 as f64).sum()), "livres"),
            "velocidade" => Bloco { peca: Peca::Nenhuma, minimo: "↓ 000 KB/s", texto: format!("↓ {}/s", tamanho(l.rede.0)), sub: format!("↑ {}/s", tamanho(l.rede.1)), ..Default::default() },
            "conexao" => ic(if l.nome_rede.is_empty() { if self.rede.load(Ordering::Relaxed) { "…" } else { tr("Sem rede") }.into() } else { cortar(&l.nome_rede, 20) }, ""),
            "ping" => l.ping.map_or_else(|| Bloco { alerta: true, ..ic(tr("sem resposta").into(), "") }, |v| Bloco { alerta: v > 200, minimo: "00 ms", ..ic(format!("{v} ms"), "") }),
            "ip" => ic(if l.ip.is_empty() { if self.rede.load(Ordering::Relaxed) { "…" } else { tr("Sem rede") }.into() } else { l.ip.clone() }, ""),
            "bateria" => self.bat.map_or_else(|| ic(tr("sem bateria").into(), ""), |(b, tomada)| Bloco { alerta: b <= 20 && !tomada, ligado: tomada, minimo: "00%", ..anel(b as f32 / 100.0, format!("{b}%"), if tomada { "na tomada" } else { "" }) }),
            "ligado" => ic(duracao(unsafe { windows::Win32::System::SystemInformation::GetTickCount64() } / 60_000), "ligado"),

            "mercado" | "conversor" => botao,
            "acao" => { let s = self.simbolo_acao(); let n = s.trim_end_matches(".SA").to_string(); self.preco(id).map_or_else(espera, |c| Bloco { sobe: Some(c.variacao() >= 0.0), ..so(format!("{n} {}", Self::preco_txt(id, c.preco)), &format!("{}%", br(c.variacao(), 2))) }) }
            _ if w.grupo == 5 => self.preco(id).map_or_else(espera, |c| Bloco { sobe: Some(c.variacao() >= 0.0), ..so(format!("{} {}", tr(w.nome), Self::preco_txt(id, c.preco)), &format!("{}%", br(c.variacao(), 2))) }),
            _ if w.grupo == 6 => { let k = EDITORIA.iter().position(|e| *e == id).unwrap_or(0); l.noticias.get(&k).filter(|v| !v.is_empty()).map_or_else(espera, |v| ic(cortar(&v[self.wd.noticia % v.len()].0, 38), "")) }

            "agenda" => {
                let h = agora();
                let ja = h.wHour as i32 * 60 + h.wMinute as i32;
                let mut v: Vec<(i32, String, String)> = p.tarefas().into_iter().filter(|t| !t.feita).filter_map(|t| { let d = t.data.filter(|d| d.dias() >= hoje.dias())?.dias(); let (n, h) = t.texto.rsplit_once(" · ").unwrap_or((&t.texto, "")); Some((d, h.to_string(), n.to_string())) }).collect();
                v.extend(p.proximo(hoje, ja).map(|(d, l)| (d.dias(), l.min.map_or(String::new(), |_| l.hora()), l.texto)));
                match v.into_iter().min() {
                Some((d, h, s)) => Bloco { alerta: d == hoje.dias(), ..ic(cortar(&s, 26), &if d == hoje.dias() && !h.is_empty() { h } else { Data::de_dias(d).quando() }) },
                None => ic(tr("Agenda livre").into(), ""),
            } }
            "frase" => { let s = p.s("frase"); if s.is_empty() { ic(tr("Escrever").into(), "") } else { so(cortar(&s, 40), "") } }
            "acordado" => Bloco { ligado: tp.acordado, ..botao },
            "cadernos" => botao,
            "letra" => ic(self.linha_da_letra().map(|i| cortar(&self.wd.x.letra[i].1, 34)).filter(|s| !s.is_empty()).unwrap_or("♪".into()), ""),
            "recente" => ic(l.recentes.first().map_or(tr("Nenhum").into(), |x| cortar(&x.0, 22)), ""),
            "baixado" => ic(l.baixados.first().map_or(tr("Nenhum").into(), |x| cortar(&x.0, 22)), ""),
            "janelas" => ic(self.grupos.iter().map(|g| g.janelas.len()).sum::<usize>().to_string(), ""),
            "prateleira" => ic(match self.wd.p.s("prateleira").lines().count() { 0 => String::new(), n => n.to_string() }, ""),
            "lixeira" => ic(if l.lixo == 0 { String::new() } else { l.lixo.to_string() }, ""),
            "volume" => Bloco { glifo: self.icone_volume(), minimo: "00%", texto: if self.vol.1 { tr("mudo").into() } else { pct(self.vol.0) }, ..Default::default() },
            "microfone" => Bloco { glifo: if self.som.mic_mudo { "\u{EC54}" } else { "\u{E720}" }, alerta: self.som.mic_mudo, texto: if self.som.mic_mudo { tr("mudo").into() } else { String::new() }, ..Default::default() },
            "brilho" => ic(l.brilho.map_or("—".into(), |b| format!("{b}%")), ""),
            "escuro" => Bloco { ligado: !sistema::windows_claro(), ..botao },
            "controles" => Bloco { glifo: if self.m.tocando { "\u{E769}" } else { "\u{E768}" }, ..Default::default() },
            "dado" | "moeda" | "decidir" | "senha" => ic(self.wd.sorte.get(id).cloned().unwrap_or_default(), ""),
            _ => botao,
        }
    }
    pub fn cronometro(&self) -> Duration { self.wd.t.crono + self.wd.t.crono_desde.map_or(Duration::ZERO, |i| i.elapsed()) }

    // ---------- Na barra ----------

    fn largura_bloco(t: &Tela, b: &Bloco) -> f32 {
        let peca = match &b.peca {
            Peca::Espaco => return 0.0, Peca::Linha => return 9.0, Peca::Nenhuma => 0.0,
            Peca::Folhas => 64.0, Peca::Binario(..) => 46.0, Peca::Barras(_) => 40.0, Peca::Grafico(_) => 56.0, Peca::Horas(v) => 44.0 * v.len() as f32, Peca::Folhinha => 26.0,
            Peca::Ponteiros(..) => 26.0, Peca::Emoji(_) | Peca::Lua(_) => 22.0, Peca::Arte(a) => a.largura(), _ => 20.0,
        };
        let txt = if b.texto.is_empty() || matches!(b.peca, Peca::Folhas | Peca::Folhinha) { 0.0 } else { t.medir(&b.texto, Fonte::Forte, 12.5, 260.0).0.max(if b.minimo.is_empty() { 0.0 } else { t.medir(b.minimo, Fonte::Forte, 12.5, 90.0).0 }) };
        let sub = if b.sub.is_empty() || b.peca == Peca::Folhinha { 0.0 } else { 5.0 + t.medir(&b.sub, Fonte::Normal, 12.0, 160.0).0 };
        18.0 + peca + if peca > 0.0 && txt > 0.0 { 7.0 } else { 0.0 } + txt + sub
    }
    /// O que vai para a barra: os escolhidos e, enquanto conta, o timer.
    pub fn na_barra(&self) -> Vec<&'static str> {
        let mut v: Vec<_> = self.pilhas().iter().map(|p| self.da_vez(p)).collect();
        if self.wd.t.timer.anda() && !self.tem("timer") { v.insert(0, "timer"); }
        if self.wd.t.pomo.anda() && !self.tem("pomodoro") { v.insert(0, "pomodoro"); }
        v
    }
    /// Os widgets em grupos: cada pilha ocupa um lugar só na barra.
    pub fn pilhas(&self) -> Vec<Vec<&'static str>> {
        let solto = |id: &str| matches!(id, "separador" | "espaco");
        let mut v: Vec<Vec<&'static str>> = vec![];
        for id in self.cfg.widgets.iter().copied() {
            match v.last_mut() { Some(p) if self.cfg.juntos.contains(&id) && !solto(id) && !solto(p[0]) => p.push(id), _ => v.push(vec![id]) }
        }
        v
    }
    /// Qual da pilha está à vista.
    pub fn da_vez(&self, p: &[&'static str]) -> &'static str { p[self.wd.giro.get(p[0]).copied().unwrap_or(0) % p.len()] }
    fn pilha_de(&self, id: &str) -> Vec<&'static str> { self.pilhas().into_iter().find(|p| p.contains(&id)).unwrap_or_default() }
    fn girar(&mut self, p: &[&'static str], d: i64) {
        if p.len() < 2 { return; }
        let n = (self.wd.giro.get(p[0]).copied().unwrap_or(0) as i64 + d).rem_euclid(p.len() as i64) as usize;
        self.wd.giro.insert(p[0], n);
    }
    /// Leva o widget, com a pilha dele, para o lugar do vizinho.
    pub fn mover_widget(&mut self, id: &str, d: i32) {
        let mut v = self.pilhas();
        if let Some(i) = v.iter().position(|p| p.contains(&id)) { let j = (i as i32 + d).clamp(0, v.len() as i32 - 1) as usize; v.swap(i, j); }
        self.cfg.widgets = v.concat();
    }
    pub fn ligar_widget(&mut self, id: &'static str) {
        let Some(i) = self.cfg.widgets.iter().position(|x| *x == id) else { return self.cfg.widgets.push(id) };
        // Sem o primeiro, o segundo assume a pilha em vez de cair na vizinha.
        let p = self.pilha_de(id);
        if p.len() > 1 && p[0] == id { self.cfg.juntos.retain(|x| *x != p[1]); }
        self.cfg.juntos.retain(|x| *x != id);
        self.cfg.widgets.remove(i);
    }
    /// Empilha com o da esquerda ou, se já divide o lugar, desfaz a pilha.
    pub fn juntar_widget(&mut self, id: &'static str) {
        let v = self.pilhas();
        let Some(i) = v.iter().position(|p| p.contains(&id)) else { return };
        if v[i].len() > 1 { self.cfg.juntos.retain(|x| !v[i].contains(x)); return; }
        if i == 0 { return; }
        self.cfg.juntos.push(id);
        self.wd.giro.insert(v[i - 1][0], v[i - 1].len());
    }
    /// A barra mostra widgets? No formato compacto, só se você quiser.
    pub fn mostra_widgets(&self) -> bool { self.cfg.op(Op::Formato) != 2 || self.cfg.op(Op::WidCompacta) > 0 }
    /// O widget encurtado para a barra compacta: o ícone e, se for breve, o valor.
    fn encurtar(id: &str, mut b: Bloco) -> Bloco {
        match &mut b.peca { Peca::Grafico(_) => { b.peca = Peca::Icone; b.glifo = info(id).glifo; } Peca::Horas(v) => v.truncate(1), Peca::Folhinha => return b, Peca::Arte(a) if a.largura() > 80.0 => { b.peca = Peca::Icone; b.glifo = info(id).glifo; } _ => {} }
        b.sub.clear();
        let tem_desenho = !matches!(b.peca, Peca::Nenhuma | Peca::Folhas | Peca::Linha | Peca::Espaco);
        if tem_desenho && b.texto.chars().count() > 11 { b.texto.clear(); b.minimo = ""; }
        b
    }
    /// Os widgets que cabem no espaço dado, com a largura de cada um.
    pub fn widgets_que_cabem(&mut self, t: &Tela, espaco: f32) -> Vec<Vec<(&'static str, Bloco, f32)>> {
        let mut caps: Vec<Vec<_>> = vec![vec![]];
        let (mut usado, mut n) = (8.0 + VAO, 0);
        let curtos = self.cfg.op(Op::Formato) == 2 && self.cfg.op(Op::WidCompacta) == 1;
        for id in self.na_barra() {
            let b = self.bloco(id);
            let b = if curtos { Self::encurtar(id, b) } else { b };
            let w = Self::largura_bloco(t, &b) + if self.pilha_de(id).len() > 1 { 7.0 } else { 0.0 };
            let extra = if b.peca == Peca::Espaco { 8.0 + VAO } else { w };
            if usado + extra > espaco { break; }
            usado += extra;
            n += 1;
            if b.peca == Peca::Espaco { caps.push(vec![]); } else { caps.last_mut().unwrap().push((id, b, w)); }
        }
        self.wd.cabem = n.min(self.pilhas().len());
        // Um separador sem nada depois não separa nada.
        for c in &mut caps { while c.last().is_some_and(|x| x.1.peca == Peca::Linha) { c.pop(); } }
        caps.retain(|c| !c.is_empty());
        caps
    }
    pub fn desenhar_widgets(&mut self, t: &Tela, itens: &[(&'static str, Bloco, f32)], mut x: f32) {
        let cy = ALTURA / 2.0;
        for (id, b, w) in itens {
            let (id, w) = (*id, *w);
            if b.peca == Peca::Linha { t.caixa(R::new(x + 4.0, cy - 8.0, 1.0, 16.0), 0.0, LINHA); x += w; continue; }
            let (r, x0) = (R::new(x, cy - 15.0, w, 30.0), x);
            let e = self.botao(0, r, 15.0, cor(0, 0.0), cor(0xFFFFFF, 0.13), Acao::Widget(id));
            let c = if b.alerta { cor(0xFF6B62, 1.0) } else { self.matiz(id) };
            // Uma pilha mostra quantos tem, e em qual está.
            let p = self.pilha_de(id);
            let mut w = w;
            if p.len() > 1 {
                w -= 7.0;
                let passo = 5.0f32.min(24.0 / p.len() as f32);
                for (k, x) in p.iter().enumerate() { t.caixa(R::new(x0 + w - 3.0, cy - passo * p.len() as f32 / 2.0 + passo * k as f32 + 1.0, 3.0, 3.0), 1.5, if *x == id { BRANCO } else { cor(0xFFFFFF, 0.28) }); }
            }
            let so_icone = b.texto.is_empty() && b.sub.is_empty();
            let mut px = x + 9.0;
            match &b.peca {
                Peca::Nenhuma | Peca::Linha | Peca::Espaco => {}
                Peca::Icone => { t.icone(b.glifo, R::new(px, cy - 10.0, 20.0, 20.0), 15.0 * e, if so_icone && !b.ligado && !b.alerta { BRANCO } else { c }); px += 27.0; }
                Peca::Central => { for (k, (dx, dy)) in [(0.0, 0.0), (9.5, 0.0), (0.0, 9.5), (9.5, 9.5)].into_iter().enumerate() { t.caixa(R::new(px + 1.0 + dx, cy - 9.0 + dy, 8.0, 8.0), 2.6, self.cor_h([235.0, 330.0, 185.0, 45.0][k])); } }
                Peca::Anel(v) => {
                    let m = (px + 10.0, cy);
                    t.arco(m, 7.5, 3.0, 0.0, 1.0, LINHA);
                    if *v > 0.01 { t.arco(m, 7.5, 3.0, 0.0, v.min(1.0), if b.ligado { cor(0x3DDC6A, 1.0) } else { c }); }
                    px += 27.0;
                }
                Peca::Emoji(g) => { t.texto(g, R::new(px - 4.0, cy - 14.0, 30.0, 28.0), Fonte::Emoji, 16.0, Lado::Centro, BRANCO); px += 29.0; }
                Peca::Lua(f) => { cartoes::desenhar_lua(t, (px + 10.0, cy), 8.5, *f); px += 29.0; }
                Peca::Ponteiros(h, m) => cartoes::ponteiros(t, (px + 13.0, cy), 12.0, *h, *m, None, c),
                Peca::Folhas => for (k, d) in b.texto.chars().enumerate() {
                    let q = R::new(px + 14.5 * k as f32 + if k > 1 { 6.0 } else { 0.0 }, cy - 11.0, 13.5, 22.0);
                    t.caixa(q, 4.0, cor(0xFFFFFF, 0.16));
                    t.texto(&d.to_string(), q, Fonte::Forte, 14.0, Lado::Centro, BRANCO);
                    t.caixa(R::new(q.x, cy - 0.5, q.w, 1.0), 0.0, cor(0, 0.35));
                },
                Peca::Binario(h, m) => for (l, (n, bits)) in [(*h, 5), (*m, 6)].into_iter().enumerate() {
                    for k in 0..bits { t.caixa(R::new(px + 7.8 * (6 - bits + k) as f32, cy - 6.5 + 8.0 * l as f32, 5.0, 5.0), 2.5, if n >> (bits - 1 - k) & 1 == 1 { c } else { LINHA }); }
                },
                Peca::Barras(v) => for (k, v) in v.iter().enumerate() {
                    let q = R::new(px + 10.5 * k as f32, cy - 9.0, 7.0, 18.0);
                    t.caixa(q, 2.5, LINHA);
                    let h = (18.0 * v).max(3.0);
                    t.caixa(R::new(q.x, q.y + 18.0 - h, 7.0, h), 2.5, if *v >= 0.9 { cor(0xFF6B62, 1.0) } else { self.cor_h([150.0, 200.0, 280.0, 40.0][k]) });
                },
                Peca::Arte(a) => { a.desenhar(t, px, cy, c); px += a.largura() + 7.0; }
                Peca::Grafico(v) => { cartoes::grafico(t, R::new(px, cy - 9.0, 56.0, 18.0), v, 1.0, c); px += 63.0; }
                Peca::Horas(v) => for (k, (g, h, n)) in v.iter().enumerate() {
                    let qx = px + 44.0 * k as f32;
                    t.texto(g, R::new(qx, cy - 14.0, 22.0, 28.0), Fonte::Emoji, 13.0, Lado::Centro, BRANCO);
                    t.texto(&format!("{n}°"), R::new(qx + 21.0, cy - 14.0, 24.0, 15.0), Fonte::Forte, 11.5, Lado::Esq, BRANCO);
                    t.texto(&format!("{h}h"), R::new(qx + 21.0, cy - 1.0, 24.0, 14.0), Fonte::Normal, 10.0, Lado::Esq, SUAVE);
                },
                Peca::Folhinha => {
                    let q = R::new(px, cy - 13.0, 26.0, 26.0);
                    t.caixa(q, 6.0, cor(0xFFFFFF, 0.14));
                    t.recortar(R::new(q.x, q.y, q.w, 9.5), 0.0);
                    t.caixa(q, 6.0, cor(0xFF6B62, 1.0));
                    t.soltar();
                    t.cru(true);
                    t.texto(&b.sub, R::new(q.x, q.y - 0.5, q.w, 10.0), Fonte::Forte, 7.5, Lado::Centro, BRANCO);
                    t.cru(false);
                    t.texto(&b.texto, R::new(q.x, q.y + 8.5, q.w, 17.0), Fonte::Forte, 13.0, Lado::Centro, BRANCO);
                }
            }
            if !matches!(b.peca, Peca::Folhas | Peca::Folhinha) {
                let fim = x + w - 9.0;
                let lt = if b.texto.is_empty() { 0.0 } else { t.medir(&b.texto, Fonte::Forte, 12.5, 260.0).0 };
                t.texto(&b.texto, R::new(px, cy - PILULA / 2.0, lt + 2.0, PILULA), Fonte::Forte, 12.5, Lado::Esq, if b.alerta { c } else { BRANCO });
                let cs = match b.sobe { Some(true) => cor(if self.tela.tema_atual().claro { 0x1C8A46 } else { 0x4ADE80 }, 1.0), Some(false) => cor(if self.tela.tema_atual().claro { 0xC0302C } else { 0xFF7B73 }, 1.0), None => SUAVE };
                t.texto(&b.sub, R::new(px + 5.0, cy - PILULA / 2.0, fim - px - 4.0, PILULA), Fonte::Normal, 12.0, Lado::Dir, cs);
            }
            x += r.w;
        }
    }

    // ---------- Relógio dos widgets ----------

    pub fn copiar(&mut self, s: &str) { let ok = copia::texto(s); self.recado_curto("\u{E8C8}", if ok { "Resultado copiado" } else { "Não deu para copiar" }); }
    /// O código sai marcado como segredo: não vai para o histórico nem para a nuvem.
    pub fn copiar_codigo(&mut self) {
        let Some(c) = self.wd.x.codigo.take() else { return };
        let ok = copia::segredo(&c);
        self.recado_curto("\u{E8C8}", if ok { "Código copiado" } else { "Não deu para copiar" });
    }
    /// Aviso rápido, para o que acabou de ser feito.
    pub fn recado_curto(&mut self, glifo: &'static str, texto: &str) {
        self.wd.recado = (glifo, tr(texto).into());
        self.avisar(Aviso::Curto);
    }
    pub fn recado(&mut self, glifo: &'static str, texto: &str, som: bool) {
        self.wd.recado = (glifo, tr(texto).into());
        self.avisar(Aviso::Recado);
        if som { tocar_alarme(); }
    }
    pub fn perguntar(&mut self, p: Pergunta) {
        self.wd.pergunta = Some(p);
        self.atualizar_ilha();
        self.pedir_quadro();
    }
    pub fn tem(&self, id: &str) -> bool { self.cfg.widgets.contains(&id) }

    /// Diz às fontes o que está à vista; o resto nem é lido.
    pub fn pedir_fontes(&self) {
        let cartao = self.painel.as_ref().and_then(|p| if let Tipo::Cartao(c) = p.tipo { Some(c) } else { None });
        let mut p = Pedido { lugar: self.wd.p.lugar(), ..Default::default() };
        let a_vista = self.visivel && !self.recolhida;
        for id in &self.cfg.widgets {
            p.bits |= if a_vista { info(id).bits } else { info(id).bits & CLIMA };
            if !a_vista { continue; }
            if let Some(a) = ATIVOS.iter().find(|a| a.0 == *id) { p.cotas.push(a.1.into()); }
            if *id == "ouro" { p.cotas.push("USDBRL=X".into()); }
            if *id == "acao" { p.cotas.push(self.simbolo_acao()); }
            if *id == "github" { p.github = self.wd.p.s("github"); }
            if let Some(k) = EDITORIA.iter().position(|e| e == id) { p.noticias.push(k); }
        }
        if (a_vista && (self.cfg.op(Op::Downloads) == 1 || self.tem("baixando"))) || cartao == Some(Cartao::Baixando) { p.bits |= BAIXANDO; }
        if self.painel.as_ref().is_some_and(|p| p.tipo == Tipo::Rapido) && self.cfg.op(Op::Rapido) > 0 { p.bits |= BRILHO; }
        match cartao {
            Some(Cartao::Mercado | Cartao::Conversor) => { p.cotas.extend(ATIVOS.iter().map(|a| a.1.to_string())); p.cotas.push(self.simbolo_acao()); }
            Some(Cartao::Noticias(k)) => p.noticias.push(k),
            Some(Cartao::Github) => p.github = self.wd.p.s("github"),
            Some(c) => p.bits |= c.bits(),
            None => {}
        }
        p.cotas.sort(); p.cotas.dedup(); p.noticias.sort(); p.noticias.dedup();
        let mut atual = self.wd.f.pedido.lock().unwrap();
        if *atual != p { *atual = p; }
    }

    /// Chamado várias vezes por segundo; só trabalha quando o segundo vira.
    pub fn tique(&mut self) {
        let t = agora();
        if t.wSecond == self.wd.t.segundo { return; }
        self.wd.t.segundo = t.wSecond;
        if self.wd.t.timer.acabou() {
            let d = self.wd.t.timer.total;
            self.wd.t.timer.preparar(d);
            self.recado("\u{E916}", "O tempo do timer acabou", true);
        }
        if self.wd.t.pomo.acabou() {
            self.wd.t.pausa = !self.wd.t.pausa;
            let pausa = self.wd.t.pausa;
            let m = if pausa { self.wd.p.n("descanso", 5) } else { self.wd.p.n("foco", 25) };
            self.wd.t.pomo.preparar(Duration::from_secs(60 * m as u64));
            self.wd.t.pomo.alternar();
            self.recado("\u{E7BE}", if pausa { "Hora da pausa" } else { "De volta ao foco" }, true);
        }
        let hora = format!("{:02}:{:02}", t.wHour, t.wMinute);
        if self.wd.p.n("alarme_ligado", 0) == 1 && hm(self.wd.p.n("alarme", 420)) == hora && self.wd.t.minuto_alarme != hora {
            self.recado("\u{EA8F}", &f!("Alarme das {hora}", "{hora} alarm"), true);
        }
        if self.wd.t.minuto_alarme != hora {
            let (hoje, fim) = (Data::hoje(), format!(" · {hora}"));
            if let Some(x) = self.wd.p.tarefas().into_iter().find(|x| !x.feita && x.data == Some(hoje) && x.texto.ends_with(&fim)) {
                self.wd.adiar = x.texto[..x.texto.len() - fim.len()].into();
                self.perguntar(Pergunta::nova("\u{EA8F}", x.texto, 90, &[("Ok", Acao::Responder(0)), ("+10 min", Acao::Faz("adiar", 10))]));
                tocar_alarme();
            }
        }
        self.wd.t.minuto_alarme = hora;
        if ["pausa", "tempo_tela", "linha_dia"].iter().any(|id| self.tem(id)) { self.contar_uso(t.wSecond); }
        // As pilhas passam sozinhas para o próximo, menos com o mouse na barra ou algo aberto.
        if t.wSecond % 10 == 0 && !self.cfg.juntos.is_empty() && self.cfg.op(Op::PilhaGira) == 1 && self.painel.is_none() && self.arr.is_none() && self.mouse.is_none_or(|m| m.0 != 0) {
            for p in self.pilhas() { self.girar(&p, 1); }
        }
        let guarda = self.cfg.op(Op::Copias) == 1;
        if guarda || self.tem("copiado") {
            let n = copia::numero();
            if n != self.wd.copia_n { self.wd.copia_n = n; self.wd.copiado = copia::ler(true).unwrap_or_default(); if guarda { let s = self.wd.copiado.clone(); self.copia_nova(s); } }
        }
        self.guardar_foco();
        self.conferir_lembretes();
        self.nt.guardar(false);
        self.arejar();
        self.pedir_fontes();
        self.conferir_widgets();
        if let Some(Painel { tipo: Tipo::Cartao(c), .. }) = &self.painel && c.anda() { self.pedir(1); }
    }
    fn contar_uso(&mut self, seg: u16) {
        use windows::Win32::System::SystemInformation::GetTickCount;
        let mut u = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        let parado = unsafe { let _ = GetLastInputInfo(&mut u); GetTickCount().wrapping_sub(u.dwTime) / 1000 };
        // Vídeo parado conta como uso até 5 minutos; depois disso é descanso.
        if parado >= 300 { self.wd.t.seguido = 0; self.wd.t.avisou_pausa = false; return; }
        self.wd.t.seguido += 1;
        if seg == 0 {
            let n = self.wd.p.hoje("tela") + 1;
            self.wd.p.por_hoje("tela", n);
            let hora = format!("tela_{}", agora().wHour);
            let n = self.wd.p.hoje(&hora) + 1;
            self.wd.p.por_hoje(&hora, n);
            // Um minuto para o programa que está na frente. Fica só no arquivo ao lado do Prisma.
            if let Some(g) = self.grupos.iter().find(|g| g.janelas.contains(&self.foco)) { let (a, n) = (g.abrir.clone(), g.nome.clone()); self.wd.p.contar_app(&a, &n); }
        }
        let lim = self.wd.p.n("limite_pausa", 50) as u32 * 60;
        if self.tem("pausa") && self.wd.t.seguido >= lim && !self.wd.t.avisou_pausa {
            self.wd.t.avisou_pausa = true;
            self.recado("\u{EC32}", "Que tal uma pausa?", false);
        }
    }
    /// Redesenha a barra só se algum widget mudou de verdade.
    pub fn conferir_widgets(&mut self) {
        if !self.visivel || self.recolhida { return; }
        let novo: String = self.na_barra().iter().map(|id| format!("{:?}", self.bloco(id))).collect();
        if novo != self.wd.resumo { self.wd.resumo = novo; self.pedir(0); }
    }
    /// Chegaram números novos das fontes.
    pub fn receber_fontes(&mut self) {
        let antes = std::mem::replace(&mut self.wd.l, self.wd.f.leitura.lock().unwrap().clone());
        if antes.baixando != self.wd.l.baixando { self.pedir(0); }
        if self.wd.l.chegou.0 != antes.chegou.0 { let s = f!("Baixado: {}", "Downloaded: {}", self.wd.l.chegou.1); self.recado_curto("\u{E896}", &s); }
        let achada = self.wd.f.achada.lock().unwrap().take();
        if let Some(r) = achada {
            self.wd.erro = r.is_none();
            if let Some((nome, la, lo)) = r {
                self.wd.p.por("cidade", nome);
                self.wd.p.por("lugar", format!("{la} {lo}"));
                self.wd.f.leitura.lock().unwrap().clima = None;
                self.wd.l.clima = None;
                self.wd.editando = false;
                self.wd.campo.clear();
                self.pedir_fontes();
            }
        }
        self.conferir_widgets();
        if self.painel.as_ref().is_some_and(|p| matches!(p.tipo, Tipo::Cartao(_))) { self.pedir(1); }
    }

    // ---------- Cliques ----------

    pub fn clicar_widget(&mut self, id: &'static str) {
        let abre = |s: &str| sistema::abrir(s);
        match id {
            "explorador" => abre("explorer.exe"), "downloads" => abre("shell:Downloads"), "documentos" => abre("shell:Personal"), "imagens" => abre("shell:My Pictures"),
            "capturas" => abre("shell:Screenshots"), "lixeira" => abre("shell:RecycleBinFolder"), "gerenciador" => abre("taskmgr.exe"),
            "ajustes" => abre("ms-settings:"), "recorte" => abre("ms-screenclip:"), "brilho" => abre("ms-settings:display"), "bateria" | "bateria_onda" | "bateria_pontos" | "bateria_nucleo" | "bateria_ponteiro" => abre("ms-settings:powersleep"),
            "barra_volume" => self.executar(Acao::Mudo), "faixa" => self.executar(Acao::PlayPause), "teclado_tela" => abre("osk.exe"), "idioma_teclado" => arte::proxima_lingua(self.foco),
            "janelas" | "visao" => sistema::tecla_win(Some(VK_TAB)), "mesa" => sistema::tecla_win(Some(VK_D)), "avisos" => sistema::tecla_win(Some(VK_N)),
            "texto_tela" => self.executar(Acao::Ferramenta("texto")), "contagotas" => self.executar(Acao::Ferramenta("cor")), "roda" => self.executar(Acao::Ferramenta("roda")),
            "acordado" => {
                if self.painel.as_ref().is_some_and(|p| matches!(p.tipo, Tipo::Menu(_))) { self.fechar_painel(); }
                self.wd.t.acordado = !self.wd.t.acordado;
                sistema::acordado(self.wd.t.acordado);
                self.recado_curto("\u{EC32}", if self.wd.t.acordado { "O PC fica acordado" } else { "O PC volta a dormir sozinho" });
            }
            "emoji" => sistema::tecla_win(Some(VK_OEM_PERIOD)),
            "bloquear" => sistema::energia(0),
            "volume" => self.executar(Acao::Mudo), "microfone" => self.executar(Acao::MicMudo), "controles" => self.executar(Acao::PlayPause), "organizar" => self.executar(Acao::Organizar),
            "escuro" => self.executar(Acao::TemaWindows(!sistema::windows_claro())),
            "dado" => { let n = sortear(6) + 1; self.wd.sorte.insert(id, n.to_string()); }
            "moeda" => { let s = ["Cara", "Coroa"][sortear(2) as usize]; self.wd.sorte.insert(id, tr(s).into()); }
            "decidir" => { let s = ["Sim", "Não"][sortear(2) as usize]; self.wd.sorte.insert(id, tr(s).into()); }
            "senha" => {
                const L: &[u8; 64] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!@#$%&*";
                let s: String = (0..16).map(|_| L[sortear(64) as usize] as char).collect();
                let ok = copiar_segredo(&s);
                self.recado("\u{E8D7}", if ok { "Senha copiada" } else { "Não deu para copiar" }, false);
            }
            _ => if let Some(c) = info(id).cartao { let x = self.centro(&Acao::Widget(id)); self.abrir_painel(Tipo::Cartao(c), x); },
        }
    }
    pub fn meio_widget(&mut self, id: &'static str) {
        match id {
            "calculadora" => sistema::abrir("calc.exe"),
            "espacos" => self.retomar_ontem(),
            "timer" => self.executar(Acao::Faz("timer", 0)), "pomodoro" => self.executar(Acao::Faz("pomo", 0)), "cronometro" => self.executar(Acao::Faz("crono", 0)),
            "alarme" => self.executar(Acao::Faz("alarme_liga", 0)), "agua" => self.executar(Acao::Faz("agua", 1)), "contador" => self.executar(Acao::Faz("contador", 1)), "organizar" => self.executar(Acao::Desfazer),
            _ => {}
        }
    }
    /// Devolve falso quando a roda deve continuar mudando o volume.
    pub fn roda_widget(&mut self, id: &'static str, passos: f32) -> bool {
        let d = if passos > 0.0 { 1 } else { -1 };
        // Em uma pilha a roda troca de widget.
        let p = self.pilha_de(id);
        if p.len() > 1 { self.girar(&p, -d); self.wd.resumo.clear(); self.pedir_quadro(); return true; }
        match id {
            "mundo" | "cidades" => { let n = (self.wd.p.n("cidade_mundo", 0) - d).rem_euclid(CIDADES.len() as i64); self.wd.p.por("cidade_mundo", n); }
            "contador" => { let n = self.wd.p.n("contador", 0) + d; self.wd.p.por("contador", n); }
            "brilho" => if let Some(b) = self.wd.l.brilho {
                let n = (b as i64 + 5 * d).clamp(0, 100) as u8;
                self.wd.l.brilho = Some(n);
                self.wd.f.leitura.lock().unwrap().brilho = Some(n);
                std::thread::spawn(move || mudar_brilho(n));
            },
            "controles" | "faixa" => self.executar(if d > 0 { Acao::Anterior } else { Acao::Proxima }),
            _ if info(id).grupo == 6 => self.wd.noticia = (self.wd.noticia as i64 - d).rem_euclid(12) as usize,
            _ => return false,
        }
        self.pedir_quadro();
        true
    }
    pub fn menu_widget(&mut self, id: &'static str) {
        let w = info(id);
        let i = |icone, nome: &str, acao| Item { icone, nome: tr(nome).into(), atalho: "".into(), acao };
        let mut v = vec![];
        if w.cartao.is_some() { v.push(i("\u{E8A7}", w.nome, Acao::Widget(id))); }
        let p = self.pilhas();
        let n = p.iter().position(|x| x.contains(&id)).unwrap_or(0);
        if n > 0 { v.push(i("\u{E76B}", "Mover para a esquerda", Acao::MoverWidget(id, -1))); }
        if self.tem(id) && n + 1 < p.len() { v.push(i("\u{E76C}", "Mover para a direita", Acao::MoverWidget(id, 1))); }
        let junto = p.get(n).is_some_and(|x| x.contains(&id) && x.len() > 1);
        if junto {
            let gira = self.cfg.op(Op::PilhaGira);
            v.push(i("\u{E895}", if gira == 1 { "Parar de girar as pilhas" } else { "Girar as pilhas sozinhas" }, Acao::Opcao(Op::PilhaGira, 1 - gira)));
            v.push(i("\u{E8C6}", "Desfazer a pilha", Acao::JuntarWidget(id)));
        } else if self.tem(id) && n > 0 && !matches!(p[n - 1][0], "separador" | "espaco") { v.push(i("\u{E81E}", "Empilhar com o da esquerda", Acao::JuntarWidget(id))); }
        if self.tem(id) { v.push(i("\u{E738}", "Tirar da barra", Acao::LigarWidget(id))); } else { v.push(i("\u{E718}", "Manter na barra", Acao::LigarWidget(id))); }
        v.push(i("\u{F246}", "Escolher widgets", Acao::Launcher(2)));
        let c = self.centro(&Acao::Widget(id));
        self.abrir_painel(Tipo::Menu(v), c);
    }
    pub fn mudou_widgets(&mut self) { self.cfg.salvar(); self.wd.resumo.clear(); self.pedir_fontes(); self.pedir_quadro(); }
}
