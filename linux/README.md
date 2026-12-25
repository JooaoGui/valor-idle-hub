# Valor Idle Hub na VPS Linux

Quatro Chromium executados na VPS, com perfis persistentes independentes. O computador local abre um painel com 1, 2 ou 4 imagens remotas, foco, reconexão e abertura separada. Login e ações do jogo continuam manuais. Ocultar um painel não pausa o navegador.

Este módulo é independente do aplicativo Windows. Não importa sessões do WebView2, não automatiza o jogo e não inclui resumo de baús, áudio remoto, proxy por conta ou garantia de anonimato. O jogo recebe o tráfego de saída da VPS e continua podendo aplicar suas regras.

## Requisitos e capacidade

- VPS Linux amd64 ou arm64 com Docker Engine e plugin Docker Compose **2.24 ou superior**. Use instalação oficial compatível com a distribuição: [Docker Engine](https://docs.docker.com/engine/install/) e [Compose](https://docs.docker.com/compose/install/linux/). Os comandos abaixo pressupõem usuário com permissão para Docker; essa permissão equivale a administração do host.
- Referência inicial para quatro navegadores: **4 vCPU, 8 GB de RAM e 10 GB livres**, além do que os serviços existentes consomem. Meça a carga real; isso não é garantia de capacidade. Deixe margem para kernel, Docker e aplicações existentes antes de iniciar.
- SSH já configurado e acessível; navegador moderno no computador local. Nenhuma porta de VNC ou HTTP precisa ser liberada no firewall da VPS.
- Primeiro build precisa de internet para Debian; navegadores precisam de saída para o site. Downloads podem ocupar vários GB durante o build.

Os limites padrão são **1 CPU, 1536 MiB RAM, 256 processos por navegador**, sem swap adicional; gateway limitado a 0,5 CPU e 128 MiB. `/dev/shm` e `/tmp` têm limites próprios e contam no consumo do container. Atingir o limite pode encerrar o navegador e perder ações ainda não salvas. Os limites não reservam recursos nem impedem a soma de sobrecarregar a VPS. Logs são rotacionados. Os volumes dos perfis não têm quota automática: acompanhe espaço em disco.

## Instalar em diretório separado

Na VPS, confira recursos, portas e serviços existentes antes de começar:

```sh
free -h
df -h
docker version
docker compose version
docker ps --format 'table {{.Names}}\t{{.Ports}}'
```

Clone em uma pasta nova, sem reutilizar checkouts de outros serviços:

```sh
git clone https://github.com/JooaoGui/valor-idle-hub.git valor-idle-remote
cd valor-idle-remote/linux
docker compose config --quiet
docker compose build --pull
docker compose up -d --wait --wait-timeout 180
docker compose ps
```

Execute sempre desta pasta. O projeto Compose chama-se `valor-idle-remote`; não reutilize esse nome em outra instalação. O único bind publicado é `127.0.0.1:8787`. Se a porta estiver ocupada, crie `linux/.env` **antes de iniciar**:

```dotenv
HUB_PORT=8788
BROWSER_MEMORY=1536m
BROWSER_CPUS=1.0
```

Não coloque senhas nesse arquivo. Use a porta escolhida nos comandos de acesso. `START_URL` pode alterar a página inicial para testes, por exemplo `about:blank`; o padrão é `https://valoridle.com.br/`. Mudanças de ambiente exigem `docker compose up -d` para recriar os containers. Os quatro volumes permanecem.

## Acessar pelo computador local

No PowerShell ou terminal **do computador local**, substitua `usuario@servidor` pelo acesso SSH da VPS:

```sh
ssh -N -T -o ExitOnForwardFailure=yes -o ServerAliveInterval=30 -L 127.0.0.1:8787:127.0.0.1:8787 usuario@servidor
```

Mantenha esse terminal aberto e visite **http://127.0.0.1:8787**. Para usar outra porta local, por exemplo 8790, troque somente o primeiro `8787` após o IP de bind: `-L 127.0.0.1:8790:127.0.0.1:8787`; abra então `http://127.0.0.1:8790`. Se a porta na VPS mudou, ajuste também o último número.

Faça login manual em cada navegador. O menu lateral do noVNC oferece teclado especial e área de transferência; o suporte a copiar/colar depende do navegador local e pode exigir usar esse menu. A imagem tem resolução fixa de 1280×800 e se ajusta ao painel. **Reconectar** recarrega a imagem remota sem apagar o perfil. **Abrir separado** oferece uma janela maior. **Voltar à grade** sai do foco; `Esc` também funciona quando o foco do teclado está no painel externo.

O painel não tem autenticação HTTP: a proteção de acesso é o SSH. Não publique `8787`, `6080` ou `5900` na internet, não use bind `0.0.0.0` e não coloque este painel atrás de um proxy público sem projetar autenticação/TLS. Outros usuários e processos locais da VPS podem acessar o loopback. Hosts Docker antigos têm ressalvas de isolamento de portas loopback: mantenha Engine atualizado e confira [a documentação de publicação](https://docs.docker.com/engine/network/port-publishing/).

## Operação

### Preset econômico opcional

O preset usa **960×600**, preferência de movimento reduzido e intervalo de polling VNC de **125 ms** (cadência nominal de até cerca de oito consultas por segundo). Isso reduz pixels da tela e espaça captura/transmissão; não limita a renderização interna do jogo nem pausa timers, JavaScript ou conexões. Animações só reduzem movimento se a página respeitar essa preferência. A versão normal continua em 1280×800/20 ms.

Depois de validar capacidade e autorizar a implantação, na pasta `linux/`:

```sh
docker compose -f compose.yaml -f compose.economico.yaml config --quiet
docker compose -f compose.yaml -f compose.economico.yaml up -d --wait --wait-timeout 180
```

Mantenha os dois `-f` nos comandos de operação desse preset. Alterar o preset recria os containers e interrompe as sessões brevemente; aguarde um momento seguro e faça backup antes. Volumes, portas e limites de recursos continuam iguais; não use um novo nome de projeto para ativá-lo nos mesmos perfis. Os limites não comprovam consumo menor nem garantem folga para outros serviços. Este preset não altera a decisão de não implantar na VPS compartilhada sem avaliação adequada.

Para voltar ao modo normal, na mesma pasta e com o mesmo projeto, use `docker compose -f compose.yaml up -d --wait --wait-timeout 180`. Se configurou `SCREEN_WIDTH`, `SCREEN_HEIGHT`, `VNC_POLL_MS` ou `REDUCED_MOTION` no ambiente/`.env`, remova essas personalizações para recuperar os defaults normais. Não é preciso apagar dados.

O preset aceita `ECO_SCREEN_WIDTH`, `ECO_SCREEN_HEIGHT` e `ECO_VNC_POLL_MS` para personalizar seus defaults. Intervalos aceitos: largura640–3840, altura480–2160, polling10–1000ms; `REDUCED_MOTION` aceita somente0/1. As mesmas opções sem o prefixo `ECO_` configuram diretamente o Compose normal. Valores inválidos fazem o processo recusar a configuração antes de abrir o perfil; Compose pode tentar reiniciá-lo até a configuração ser corrigida.

Veja [baseline Windows e limites da comparação](../docs/MODO-ECONOMICO.md). Não há medição pós-mudança com o jogo nesta versão.

### Duas inicializações no Windows

Na raiz do repositório há dois launchers independentes. Nenhum copia, sincroniza, importa ou apaga perfis:

```powershell
# Aplicativo Windows; usa os perfis locais existentes.
.\iniciar-local.ps1 -ExecutablePath 'C:\caminho\valor-idle-hub.exe'

# Somente túnel + interface da VPS; navegadores/perfis continuam no Linux.
.\iniciar-vps.ps1
# Porta local diferente ou hub instalado em outra porta remota:
.\iniciar-vps.ps1 -LocalPort 8790 -RemotePort 8787
```

O launcher local também procura o executável ao lado do script e nos diretórios de build conhecidos. Ele não compila nem baixa executáveis. O launcher VPS não instala nem inicia containers: a instalação remota precisa estar ativa. Ele mantém apenas o processo SSH criado por ele e o encerra ao pressionar Enter. Fechar a interface não interrompe os navegadores remotos.

Configure `VPS_HOST`, `VPS_USER`, `VPS_PORT` (padrão 22) e opcionalmente `VPS_KEY_PATH` nas variáveis de ambiente do usuário Windows, fora do repositório. O script procura cada variável nos escopos Process, User e Machine, nessa ordem; mudanças persistidas são lidas mesmo que o terminal já estivesse aberto. Não configure senha: o SSH usa chave/agente em modo não interativo. Uma chave criptografada precisa estar carregada no agente. Na primeira conexão, faça SSH manual, confira a identidade do servidor e aceite sua chave somente depois dessa conferência; o launcher mantém as verificações padrão do OpenSSH e falha se precisar de interação. Valores reais de acesso não pertencem a este guia.

O armazenamento do hub Windows fica em `%LOCALAPPDATA%\ValorIdleHub`; o remoto usa exclusivamente os volumes Linux. É possível abrir ambos, mas são instalações distintas. O mesmo navegador/site pode impor regras para sessões simultâneas.

```sh
docker compose ps
docker compose logs --tail 30 browser-1 gateway
docker compose stats --no-stream
docker compose restart browser-1
docker compose stop
docker compose start
```

Fechar o navegador local ou o túnel não para o jogo na VPS. `stop` encerra os processos com tempo para gravar os perfis; `start` retoma os mesmos containers. `docker compose down` remove containers/rede e preserva volumes. **Não use `down --volumes` na instalação real**: isso apaga os perfis. Não use `docker system prune --volumes` como manutenção deste módulo. Se quiser parar apenas esta instalação, use os comandos Compose desta pasta; não pare o Docker inteiro.

No encerramento, o runtime pede ao gerenciador de janelas que feche Chromium normalmente e aguarda até oito segundos antes de desligar Xvfb e os demais grupos. A limpeza restante tem até vinte segundos, dentro do período de graça de trinta segundos do Compose. Se o navegador travar, impedir o fechamento ou houver falha abrupta, ainda pode haver perda de ações/gravações recentes; mantenha backups e pare em um momento seguro.

Perfis são volumes `valor-idle-remote_profile-1` até `profile-4`. Cada um deve ser montado em exatamente um navegador por vez. Uma falha de Xvfb, gerenciador de janelas, VNC, websockify ou Chromium encerra a sessão e o Compose tenta reiniciá-la. O healthcheck testa X, VNC e HTTP; marcar `unhealthy` sozinho não reinicia um processo travado. Examine logs e use `restart` se necessário. Uma sessão do site ainda pode expirar por decisão do servidor.

## Backup consistente

Os perfis contêm cookies e credenciais. O armazenamento do Chromium usa `--password-store=basic` para funcionar sem chaveiro gráfico; trate o volume e o backup como **dados sensíveis sem proteção de chaveiro**. Restrinja acesso ao host e mantenha cópias criptografadas fora dele. Não versione esses arquivos.

No shell Linux da VPS, a partir de `linux/`, faça backup com os navegadores parados. Os comandos criam uma pasta nova fora do repositório e não apagam backups anteriores:

```sh
set -eu
umask 077
backup_dir="$HOME/valor-idle-backups/$(date +%Y%m%d-%H%M%S)"
mkdir -p "$backup_dir"
docker compose stop
for i in 1 2 3 4; do
  docker compose run --rm --no-deps -T --entrypoint tar "browser-$i" \
    -C /data/profile --exclude='./Singleton*' -czf - . > "$backup_dir/profile-$i.tar.gz"
  tar -tzf "$backup_dir/profile-$i.tar.gz" >/dev/null
done
docker compose start
printf 'Backup: %s\n' "$backup_dir"
```

Se houver erro, os navegadores ficam parados; corrija a causa antes de usar `docker compose start`. Transfira a pasta para armazenamento protegido e valide uma restauração. A pasta de backup fica fora do contexto de build.

## Restaurar sem sobrescrever perfis existentes

Use somente backups próprios e confiáveis. Restaure em **volumes novos e vazios**, por exemplo uma instalação de recuperação com nome de projeto diferente. Não remova os volumes originais para testar. No shell Linux, defina o diretório de um backup existente:

```sh
set -eu
backup_dir="$HOME/valor-idle-backups/AAAAMMDD-HHMMSS"
export COMPOSE_PROJECT_NAME=valor-idle-recovery
export HUB_PORT=8791
docker compose build
for i in 1 2 3 4; do
  test -s "$backup_dir/profile-$i.tar.gz"
  docker compose run --rm --no-deps -T --entrypoint python3 "browser-$i" \
    -c 'from pathlib import Path; assert not any(Path("/data/profile").iterdir()), "Volume deve estar vazio"'
done
for i in 1 2 3 4; do
  docker compose run --rm --no-deps -T --entrypoint tar "browser-$i" \
    -C /data/profile --no-same-owner -xzf - < "$backup_dir/profile-$i.tar.gz"
done
docker compose up -d --wait --wait-timeout 180
```

Acesse a porta 8791 por túnel para conferir; evite interagir simultaneamente com a mesma conta na instalação original. Enquanto operar a recuperação, mantenha as duas variáveis no shell ou use `docker compose -p valor-idle-recovery` e a porta correspondente. Para voltar ao contexto original, use `unset COMPOSE_PROJECT_NAME HUB_PORT`.

## Atualização

Faça backup primeiro. Com checkout limpo, registre `git rev-parse HEAD` e as imagens atuais, atualize para o commit/release desejado e reconstrua:

```sh
git pull --ff-only
docker compose build --pull --no-cache
docker compose up -d --wait --wait-timeout 180
docker compose ps
```

O build usa `debian:trixie-slim` e pacotes assinados da distribuição, incluindo atualizações de segurança do Chromium/nginx; as versões exatas variam com a data. Registre-as com:

```sh
docker compose exec -T browser-1 chromium --version
docker compose exec -T browser-1 dpkg-query -W novnc websockify x11vnc
docker compose exec -T gateway nginx -v
```

Não atualize o sistema dentro de containers em uso: reconstrua as imagens. Em caso de regressão, preserve os volumes e os backups; use o commit/imagem anterior com **uma cópia do perfil anterior à atualização**, pois Chromium mais novo pode migrar dados de forma incompatível com versões antigas.

## Segurança e limitações técnicas

- Containers executam sem root, sem capabilities, sem mounts do host ou socket Docker, com root filesystem somente leitura e limites. VNC escuta apenas no loopback do container; websockify só na rede Docker exclusiva deste projeto.
- O Chromium usa `--no-sandbox` por compatibilidade com ambientes Docker restritos. Isso remove sua sandbox interna; o isolamento restante é do container/host e não equivale à sandbox completa do navegador. Mantenha as imagens atualizadas, use a sessão para o jogo e não monte arquivos sensíveis do host. Esta configuração não serve para navegação arbitrária de usuários não confiáveis.
- As quatro sessões compartilham a saída de rede da VPS. Isolamento de perfis separa dados locais, sem garantir indetectabilidade ou autorização para múltiplas contas.
- A sessão gráfica não transmite áudio; uploads/downloads permanecem na VPS e não há sincronização de arquivos. Não há API de automação, debugger publicado ou criação de contas.
- O gateway só aceita Host local e recusa Origin externo; isso reduz acesso via páginas de terceiros e não substitui o túnel. Use exatamente localhost ou 127.0.0.1 na URL local.

## Verificação de desenvolvimento

Com Python 3.10+ e Docker/Compose ativos:

```sh
docker compose config --quiet
docker compose build
python3 tests/smoke.py
# Se Node.js estiver disponível, teste também os controles da interface:
node tests/test-ui.cjs
```

No Windows, execute `powershell -NoProfile -File linux/tests/test-launchers.ps1` a partir da raiz para testar os launchers com processos simulados, sem conexão à VPS.

O smoke usa projeto com nome aleatório, porta loopback livre e site de teste local, sem acessar o jogo. Verifica quatro WebSockets com protocolo RFB, rotas de assets, fronteiras de publicação, cookies/localStorage independentes e persistentes após reinício/recriação e recuperação de falha de componente. Ao terminar remove **somente os containers/volumes criados por ele**. Requer capacidade para quatro navegadores adicionais; não o execute em VPS carregada. Não comprova compatibilidade de login do jogo ou desempenho da VPS.

Referências consultadas: [Debian 13](https://www.debian.org/releases/trixie/), [pacote noVNC 1.6](https://packages.debian.org/trixie/novnc), [Chromium](https://packages.debian.org/trixie/chromium), [nginx](https://packages.debian.org/trixie/nginx), [parâmetros noVNC](https://novnc.com/noVNC/docs/EMBEDDING.html), [Compose](https://docs.docker.com/reference/compose-file/services/) e [proxy WebSocket nginx](https://nginx.org/en/docs/http/websocket.html).
