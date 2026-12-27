# Garimpo — caçador de pastas pesadas

App desktop em **Rust** (Tauri 2) que vasculha os discos do PC em paralelo e mostra
onde o espaço está sendo gasto: pastas pesadas, arquivos grandes, sugestões de faxina
e um explorador com o tamanho de cada pasta.

> [!WARNING]
> ## Em progresso: este projeto ainda não está completo
> O app está em desenvolvimento e ainda não tem uma versão pronta para baixar. Ele apaga arquivos, então confira a análise antes de remover qualquer coisa.

| Já funciona | Ainda falta |
| --- | --- |
| Varredura paralela dos discos | Primeira versão para baixar |
| Limpeza rápida e faxina sugerida | Testes automatizados |
| Análise de risco antes de apagar |  |

![Painel do Garimpo com dados de exemplo](docs/painel.png)

Antes de apagar, o app diz o que é a pasta e qual o risco:

![Análise de uma pasta de projeto, marcada como alto risco](docs/analise.png)

As telas acima usam dados de exemplo.

## Requisitos

Windows 10 ou 11, com o Microsoft Edge WebView2 (já vem instalado).

> Para ver pastas de sistema e de outros usuários, abra como administrador
> (botão direito → *Executar como administrador*). Sem isso, essas pastas aparecem
> como "sem permissão" e o resto funciona normal.

## Compilar

```powershell
cargo run --release
```

- Com o toolchain MSVC (padrão do rustup no Windows) é preciso ter o
  *Visual Studio Build Tools* com "Desenvolvimento para desktop com C++".
- O executável sai em `target\release\garimpo.exe`.
- Instalador (opcional): `cargo install tauri-cli --version "^2"` e depois `cargo tauri build`.

## O que tem

| Tela | O que mostra |
| --- | --- |
| **Painel** | Total analisado, discos com espaço livre, do que o disco é feito (vídeos, jogos, etc.), maiores pastas, maiores arquivos e quanto dá pra liberar |
| **Pastas pesadas** | Pastas ≥ 100 MB onde o peso não vem quase todo de uma única subpasta. "Só as mais específicas" esconde as pastas-mãe |
| **Arquivos grandes** | Os 300 maiores arquivos (≥ 16 MB) |
| **Explorar** | Navegação pasta a pasta com barra de composição e tamanhos |
| **Limpeza rápida** | Lixo seguro com um clique: Temp, cache de navegadores e apps, shaders, dumps, logs, caches de dev, **backups antigos do Minecraft (mantém só o mais recente de cada mundo)**, Lixeira |
| **Jogos** | Steam, Epic, GOG, Xbox, EA/Ubisoft/Riot (registro), instâncias de Minecraft e jogos soltos; último jogo, horas jogadas, "dá pra desinstalar", versões não oficiais e onde ficam os saves |
| **Faxina sugerida** | `node_modules`, `target` do Cargo, caches, Temp, `.gradle`, relatórios de falha… |

### Filtro por datas
Nas listas e no Explorar: **Último uso** ou **Modificação**, com períodos prontos
("há mais de 1 ano", "nos últimos 30 dias"…) ou um intervalo personalizado, e
ordenação por "sem uso há mais tempo". Se o Windows estiver com o registro de
último acesso desligado (padrão em discos grandes), o app avisa e usa a data de modificação.

### Análise de contexto
Antes de apagar qualquer coisa (ou pelo botão **Analisar**), o app identifica o que é:
mundo/instância do Minecraft, projeto com Git, arquivos pessoais, jogo (e se é crack/repack),
programa instalado, cache recriável, disco virtual do WSL, pasta na nuvem… e dá um nível
de risco. Em **alto risco** é preciso marcar "li a análise" para liberar o botão.

### Jogos não oficiais
Detecta arquivos de crack/emulador (Goldberg, CODEX, OnlineFix, CreamAPI, repacks FitGirl/DODI…).
Esses jogos não têm desinstalador da loja: o app avisa que desinstalar = apagar a pasta
inteira, mostra se a pasta divide espaço com outros jogos (para você não apagar a pasta-mãe)
e onde ficam os saves do emulador, que não são apagados junto.

Em qualquer lista: **→** abre a pasta no app, **↗** abre no Explorador do Windows,
**🗑** remove. A remoção manda para a **Lixeira** por padrão; apagar de vez exige
marcar uma caixa de confirmação.

Atalhos: `F5` vasculha · `Ctrl+F` filtra · `Backspace` sobe uma pasta no Explorar · `Esc` fecha o diálogo.

## Segurança

O app se recusa a apagar: raízes de disco, tudo dentro de `C:\Windows`,
`Program Files`, `ProgramData`, a pasta do usuário e suas pastas principais
(Documentos, Downloads, Desktop, AppData…), `pagefile.sys`/`hiberfil.sys` e o
próprio Garimpo. Nessas, entre na pasta e escolha o que remover lá dentro.

## Como a varredura é rápida

- `read_dir` no Windows usa `FindFirstFileW/FindNextFileW`, que já trazem tamanho e
  tipo de cada arquivo: não há chamada extra por arquivo.
- Cada subpasta vira uma tarefa no pool do **rayon** (work-stealing), usando todos os núcleos.
- Junções e links simbólicos são ignorados (nada é contado em dobro).
- A árvore em memória é "podada": pastas < 8 MB guardam só os totais, então a
  memória fica baixa mesmo com milhões de pastas.
- Depois de remover algo, só o trecho afetado da árvore é atualizado — não precisa
  vasculhar tudo de novo.

## Estrutura

```
src/main.rs      comandos Tauri, proteção, remoção, atualização da árvore
src/scanner.rs   varredura paralela, categorias, pastas pesadas, sugestões
src/drives.rs    lista de discos e espaço livre (Win32)
ui/              interface (HTML/CSS/JS puro, sem build de front-end)
```
