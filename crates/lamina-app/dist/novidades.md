# Novidades do Lamina

As notas de cada versão, em linguagem simples. O Lamina mostra estas notas em "O que há de novo"
depois de atualizar, e a release copia daqui a seção da versão (`cargo xtask versao`). Versão nova
entra no topo, como `## [0.1.0-beta.5] - 2026-10-24`; o que ainda não saiu fica em
`## [Não lançado]`, que o Lamina não mostra.

Cada item diz o que mudou e como ver a mudança, em linguagem de fotógrafo:
`- **O que mudou.** Explicação curta. Experimente: o que fazer para ver.` O `cargo xtask versao`
avisa (sem impedir a versão) quando um item não tem "Experimente:". No fim do item, um comentário
que a página da versão não mostra põe a ilustração (um arquivo de `novidades/`) e o comando do
botão "Experimente agora": `<!-- imagem: atalhos.png; comando: ajuda.atalhos -->`. O comentário também
aceita `tipo: novo` ou `melhoria`, `video:` com o endereço de uma página `site/v/<nome>.html`, `fixada: sim`
(no máximo 3 por versão) e `so: windows`, `mac` ou `linux`. A imagem, quando existe, vem sempre primeiro, e
todo item com `video` ou `fixada` precisa dela.

## [Não lançado]

## [0.1.0-beta.10.3] - 2026-12-07

Esta versão conclui melhorias de desempenho, reorganiza páginas ao mover fotos e corrige a navegação dos layouts.

- **A página acompanha as fotos.** Ao mover uma foto sem troca, o Lamina remove o quadro da origem e reorganiza a página para a quantidade restante, sem deixar placeholder. Se a diagramação foi feita à mão, você escolhe entre atualizar o layout ou manter o desenho e substituir a foto. Experimente: mova uma foto para a página vizinha e observe a origem se ajustar.
  <!-- tipo: correção -->
- **As setas percorrem os layouts.** ↑ e ↓ continuam trocando as opções depois que a origem se reorganiza, mesmo com fotos selecionadas no navegador. Experimente: mova uma foto sem troca e pressione ↓ para avançar pelos layouts.
  <!-- tipo: correção -->
- **Importação ajustada ao computador.** O Lamina aumenta o trabalho simultâneo quando há mais núcleos e memória disponível, com um teto de 1,1 GB de Working Set; em computadores mais modestos, reduz o lote para preservar a memória. Experimente: importe uma pasta grande e continue usando o computador durante o preparo.
  <!-- tipo: melhoria -->
- **Miniaturas que terminam de carregar.** Se uma miniatura falha enquanto o Lamina ainda prepara o álbum, ele espera essa primeira leva acabar e tenta de novo uma vez. Uma foto ilegível não deixa as tentativas se repetirem sem parar. Experimente: abra um álbum com muitas fotos e veja as miniaturas aparecerem conforme ficam prontas.
  <!-- tipo: correção -->
- **Pacotes menores no Mac.** Os downloads Apple Silicon e Intel ficam abaixo do limite de 60 MB e mantêm o pacote universal como alternativa para instalações existentes. Experimente: baixe a versão para a arquitetura do seu Mac na página de versões.
  <!-- tipo: melhoria -->

## [0.1.0-beta.10.2] - 2026-11-18

Esta versão deixa a diagramação mais leve — a lâmina responde na hora e com nitidez — e garante que o nome do álbum não quebre a gravação do PDF.

- **Fotos na lâmina sem espera.** Ao clicar numa foto para colocá-la na lâmina, ela aparece
  logo — antes, cada clique entrava numa fila e atrasava as fotos seguintes.
  Experimente: diagramar várias fotos em sequência e ver cada uma entrar na hora.
  <!-- tipo: correção -->
- **Cópia de tela mais nítida.** A foto na lâmina não aparece mais borrada enquanto você
  trabalha: a versão mostrada na tela tem a nitidez certa para conferir o enquadramento.
  Experimente: coloque uma foto na lâmina e compare com a visualização ampliada (Espaço).
  <!-- tipo: correção -->
- **A lâmina vem primeiro.** Enquanto o Lamina prepara as fotos em segundo plano, o que está
  na lâmina tem prioridade — mexer no álbum não fica mais lento por causa das outras fotos.
  Experimente: importe uma pasta grande e continue diagramando durante a preparação.
  <!-- tipo: correção -->
- **Nome do álbum e PDF sempre válidos.** Criar ou renomear um álbum avisa na hora se o nome
  tiver caracteres proibidos para arquivos (como `:` ou `/`); e álbuns antigos que já tinham esses
  caracteres continuam abrindo e exportam o PDF normalmente.
  Experimente: renomear o álbum no topo com `:` e exportar um álbum antigo em PDF.
  <!-- tipo: correção -->

## [0.1.0-beta.10.1] - 2026-11-10

Esta versão corrige os detalhes que a conferência no aplicativo apontou.

- **Alinhar à lâmina no lugar certo.** O seletor de moldura do painel de alinhar está na linha
  dos botões de distribuir, logo abaixo do "Alinhar à base" — e com ele marcado, alinhar à
  direita (ou a qualquer lado) encosta na borda da página, sem parar uns milímetros antes.
  Experimente: organize (tecla O), marque o seletor e alinhe uma foto à direita.
  <!-- tipo: correção -->
- **Menus da barra arrumados.** O painel dos menus Alinhar, Igualar e Distribuir termina no
  último botão — antes descia até o fim da janela com uma moldura escura — e o texto das linhas
  cabe no painel, sem vazar. Experimente: clique em Alinhar na barra do organizar.
  <!-- tipo: correção -->
- **Abertura fluida.** A janela abre maximizada, sem a pausa logo após a abertura.
  Experimente: abra o Lamina e confira a janela ocupar a tela de uma vez.
  <!-- tipo: correção -->
- **Animações das novidades.** A página "O que há de novo" ganhou as animações das últimas
  funções, e o botão Fechar ficou destacado para achar a saída.
  <!-- tipo: melhoria -->

## [0.1.0-beta.10] - 2026-11-09

Esta versão traz a visualização das fotos, as guias de edição, os modelos reformados, a ordenação das fotos, o início rápido e mais.

- **Ver a foto grande.** Clique numa foto do painel de fotografias: ela aparece na lateral direita,
  com o enquadramento do quadro. Aperte Espaço: a foto abre ampliada no centro da tela — Esc fecha,
  as setas folheiam o álbum. Arraste a miniatura da lateral para reenquadrar a foto no quadro, sem
  abrir o modo de recorte. Experimente: clique numa foto e aperte Espaço.
  <!-- imagem: ver-a-foto-grande.png; comando: ajuda.atalhos; tipo: novo -->
- **Guias de alinhamento em qualquer edição.** Ao arrastar ou redimensionar uma foto na lâmina, as
  linhas guia mostram quando o espaçamento fica igual ao de outro vão e quando o tamanho chega ao
  de outra foto, com as marcas em destaque. Selecione várias fotos com Ctrl+clique e mexa todas de
  uma vez, com as alças do grupo. Experimente: arraste uma foto perto de outra.
  <!-- tipo: melhoria -->
- **Alinhar pela lâmina.** No painel de organizar, os botões de Alinhar e Distribuir ganham um
  seletor: marcado, os comandos valem em relação à área da lâmina inteira (centralizar o grupo,
  distribuir com as pontas iguais), como no Photoshop. Experimente: organize (tecla O), selecione
  fotos e clique no seletor de moldura.
  <!-- imagem: alinhar-pela-lamina.png; tipo: novo -->
- **Modelos reformados.** A faixa de modelos (tecla L, ou o botão na barra de cima) passou a
  priorizar os desenhos que preenchem mais a lâmina, sem as repetições que só mudavam a posição das
  fotos; "layout" virou "modelo" em toda a interface. Há modelos de fábrica, que você pode
  ocultar e restaurar. Experimente: aperte L e folheie as opções.
  <!-- tipo: melhoria -->
- **Ordenação das fotos.** O painel de fotografias ganhou o seletor "Ordenar": por data de captura,
  por nome do arquivo ou uma ordem personalizada sua — arraste as fotos na grade para montá-la. A
  montagem automática da janela segue a ordem escolhida. Experimente: clique em "Ordenar" no
  cabeçalho do painel de fotos.
  <!-- imagem: ordenacao-das-fotos.png; tipo: novo -->
- **Início rápido.** O botão "Início rápido" (e Arquivo, Início rápido) cria um álbum vazio com o
  tamanho padrão, sem perguntas: as fotos e o tamanho você escolhe depois, e as lâminas se
  readequam sozinhas. Experimente: feche o álbum e clique em "Início rápido".
  <!-- imagem: inicio-rapido.png; comando: arquivo.inicio-rapido; tipo: novo -->
- **Salvar como modelo no organizar.** Ajustou os quadros à mão no modo organizar? O botão direito
  num quadro agora guarda o desenho como modelo, sem sair do modo. Também no menu Modelo.
  Experimente: organize, ajuste e clique com o botão direito num quadro.
  <!-- tipo: melhoria -->
- **O painel de fotos no organizar.** As fotografias continuam à mão dentro do modo organizar,
  com a divisória de altura arrastável — e a barra de cima ganhou o botão da faixa de modelos.
  Experimente: aperte O e arraste a borda de cima do painel de fotos.
  <!-- tipo: melhoria -->

## [0.1.0-beta.9] - 2026-11-02

Esta versão traz a capa fotográfica, a aprovação do cliente, o tema claro com preferências, uma tela inicial nova e uma página de novidades nova.

- **Capa fotográfica.** Uma caixa só, com desenho ao vivo, para as medidas calculadas pelo álbum, a medida total do laboratório
  ou o arquivo-guia. A capa pode ter outra medida que as lâminas, a lombada acompanha o álbum e as fotos seguem na mesma
  edição. Verso, Lombada, Frente e as guias na tela; texto em pé na lombada; exporta junto com as lâminas, sozinha ou sem
  ela, em `capa.jpg` ou `<nome>-capa.pdf`. A IA cria e edita a capa. Experimente: abra Arquivo, "Criar a capa…".
  <!-- imagem: capa-fotografica.png; comando: capa.criar; tipo: novo; fixada: sim -->
- **Aprovação do cliente.** A janela Exportar ganha a aba "Para aprovação do cliente": imagens JPG leves para web, com número
  da lâmina e marca-d'água opcional, e um álbum animado num arquivo HTML só, que o cliente folheia, marca e responde pelo
  WhatsApp ou pelo e-mail dele, sem servidor. O código da prova diz qual versão o cliente viu; os nomes começam com `web-` e
  nunca se misturam com os da impressão, que continua igual, byte a byte. Experimente: abra Arquivo, "Exportar…", e escolha a
  aba "Para aprovação do cliente".
  <!-- imagem: aprovacao-cliente.png; comando: arquivo.exportar; tipo: novo -->
- **Tema claro.** Agora o Lamina tem tema escuro, claro ou segue o sistema, na janela inteira, inclusive na barra de título; a
  lâmina e a exportação não mudam. Experimente: abra Editar, Preferências…, e escolha Claro.
  <!-- imagem: tema-claro.png; tipo: novo; fixada: sim -->
- **As preferências.** A cor em volta da lâmina passa a ser escolha sua (inclusive cinza 18%, para julgar as fotos), e o
  tamanho do texto da janela vai até 130%. Tudo vale na hora e fica lembrado. Experimente: abra Editar, Preferências…, e
  clique em Cinza 18%.
  <!-- comando: editar.preferencias; tipo: novo -->
- **A barra de atualização amarela.** Quando o Lamina acha uma versão nova, a barra agora é amarela com letras pretas, nos
  dois temas, e aparece assim que a versão é encontrada, sem esperar o download terminar. Se o download falhar, a barra some e
  um aviso explica. Experimente: espere a próxima versão chegar.
  <!-- tipo: melhoria -->
- **Os layouts que você escolhe sobem na lista.** Ao sair de uma lâmina, o Lamina conta o layout que você escolheu nela, se
  ainda estiver em uso. Os mais escolhidos sobem nas listas e pesam na montagem, sem passar dos favoritos. Fica só no seu
  computador, sem nome, foto nem data, e "Apagar o aprendizado de layouts…" (no menu Layout) volta à ordem original.
  Experimente: troque o layout de algumas lâminas e veja os mais usados subirem na faixa (L).
  <!-- tipo: melhoria -->
- **Uma tela inicial nova.** O último álbum aberto vem grande, e um clique em "Continuar" volta para a lâmina
  em que você parou. Os outros ficam embaixo, com os fixados primeiro. Num álbum com capa, a imagem é a capa aberta.
  Experimente: feche o álbum pelo botão Início e veja o álbum esperando por você.
  <!-- comando: arquivo.abrir; tipo: novo -->
- **O modo organizar mais limpo.** No notebook, Alinhar, Igualar e Distribuir ficam à vista, e as margens de
  segurança passam a cinza, para não parecerem seleção. O fundo ganhou "Outra cor…", com um quadro para escolher a
  cor no clique. Experimente: dê dois cliques fora dos quadros de uma lâmina e abra "Outra cor…" no painel.
  <!-- imagem: barra-organizar.png; comando: lamina.organizar; tipo: melhoria -->
- **Uma página de novidades.** "O que há de novo" agora cobre a janela e mostra tudo de uma vez: em cada versão, a data e
  as novidades inteiras, sem precisar clicar para ler. Dá para filtrar e buscar sem internet, e cada novidade tem o botão
  que já abre o recurso. A animação de cada novidade toca com um clique, e os destaques com vídeo abrem o navegador.
  Experimente: abra Ajuda, "O que há de novo…", e digite uma palavra na busca.
  <!-- imagem: pagina-novidades.png; comando: ajuda.novidades; tipo: novo -->
- **Página e lâmina em branco.** Clique direito no fundo de uma página marca "Página em branco", e as fotos dela passam para
  a outra página. "Nova lâmina em branco" cria a folha antes ou depois da atual, e o álbum pode começar com uma folha em
  branco. A montagem e a troca de layouts respeitam a marca. Experimente: clique com o botão direito no fundo de uma página e
  marque "Página em branco".
  <!-- tipo: novo -->
- **Diálogos e menu de botão direito na direção nova.** Os diálogos ganham moldura e altura iguais, o Tab fica dentro deles,
  Esc cancela e o foco entra e volta ao lugar certo; o Novo álbum cabe num notebook sem rolar. O menu de botão direito, o
  mesmo na lâmina e na grade de fotos, mostra os atalhos à direita de cada item e anda pelas setas. Experimente: dê dois
  cliques numa foto e clique com o botão direito na lâmina.
  <!-- tipo: melhoria -->
- **Foto com faixa cinza.** Logo depois de importar, uma foto da lâmina vizinha podia aparecer com uma faixa cinza embaixo, até
  você trocar de álbum. Isso não acontece mais, e a exportação nunca foi afetada. Experimente: importe um álbum novo e passe pelas
  lâminas.
  <!-- tipo: melhoria -->

## [0.1.0-beta.8.1] - 2026-10-31

Esta versão corrige a recuperação do trabalho depois de uma queda.

- **O trabalho não salvo não se perde ao abrir pelo arquivo.** Se o Lamina ou o computador desligava e
  você abria o álbum com dois cliques no arquivo, a cópia de segurança era apagada sem perguntar. Fechar o
  Lamina com a pergunta aberta também a apagava. Agora a pergunta "Recuperar?" aparece sempre, e a cópia
  só sai quando você responde. Experimente: mude um layout, espere um minuto, feche o Lamina à força e
  abra o álbum com dois cliques no arquivo.

## [0.1.0-beta.8] - 2026-10-31

Esta versão traz layouts que enchem a lâmina até a borda, põe as fotos maiores primeiro nas sugestões, dá mais espaço à lâmina numa janela redesenhada e deixa o Lamina mais leve.

- **Layouts sem borda.** De 2 a 24 fotos, agora há layouts em que as fotos vão até a borda do papel,
  separadas só pelo espaço que você escolheu para o álbum; com espaço 0, ficam coladas. Eles cortam
  até 35% de cada foto, ou até 15% com o corte "Pouco". Com o corte "Nada", ficam desligados. Dá para
  desligar no álbum novo, em "Layouts sem borda". Experimente: abra a faixa de layouts com a
  tecla L e veja os que têm "Sem borda" no nome.
  <!-- imagem: layouts-sem-borda.png; comando: ver.faixa-layouts -->
- **As fotos maiores vêm primeiro.** As sugestões começam pelos layouts em que as fotos ficam maiores,
  e os que deixam muito branco vão para o fim. Por isso, ao arrastar ou tirar uma foto, a lâmina tende
  a se refazer mais cheia, com mais recorte. Na montagem automática, depois de duas lâminas até a borda
  vem uma mais calma. Experimente: arraste uma foto para uma lâmina e aperte ↓ para ver as outras opções.
  <!-- imagem: fotos-maiores-primeiro.png -->
- **A lâmina ganhou espaço.** Lâminas e Sequência viraram abas de uma faixa só, as fotos abrem com uma
  linha e a faixa encolhe em janela baixa. O painel da direita ficou organizado em Álbum, Impressão e
  Lâmina, os limites de páginas aparecem na barra de cima, e uma sombra na tela marca a dobra, sem ir
  para a impressão. Cinzas neutros em volta ajudam a julgar a cor das fotos. Experimente: ligue e
  desligue a sombra em Ver, Sombra da dobra.
  <!-- imagem: lamina-com-mais-espaco.png; comando: ver.sombra-dobra -->
- **O Lamina ficou mais leve.** Exportar com fotos de 24 MP caiu de cerca de 3 GB para 0,8 GB de memória,
  em troca de levar de 13% a 29% mais tempo. Importar gasta 57% menos memória no mesmo tempo, e editar
  não copia mais o álbum. Os arquivos exportados continuam idênticos. Experimente: exporte um
  álbum grande com outros programas abertos.
  <!-- imagem: mais-leve.png; comando: arquivo.exportar -->
- **Fotos que não apareciam.** Em computadores em que o programa não consegue usar o OpenGL, as lâminas
  vizinhas e as fotos nítidas não chegavam à tela, e parte da lâmina podia ficar cinza. Em qualquer
  computador, uma foto também podia se perder ao chegar entre dois desenhos da janela. Fechar esta
  janela de novidades agora também devolve a memória das ilustrações. Experimente: passe de lâmina com
  → e veja as fotos ficarem nítidas.

## [0.1.0-beta.7] - 2026-10-29

Esta versão traz as fontes do computador nos textos, reencontra as fotos que mudaram de lugar, tira fotos do álbum pela grade, simplifica a escolha do tamanho, deixa editar os textos que já estão na lâmina e leva fotos de uma lâmina para outra pela Sequência.

- **As fontes do computador nos textos.** O campo Fonte da aba Quadro abre uma lista com busca: em
  cima, as 6 fontes do Lamina; embaixo, todas as fontes instaladas no seu computador, cada nome
  escrito na própria fonte. O texto sai na fonte escolhida na tela e na exportação. Se o álbum for
  aberto num computador que não tem a fonte, o texto aparece em Inter, com aviso. Experimente:
  selecione um texto, clique em Fonte e digite parte do nome de uma fonte.
  <!-- imagem: fontes-do-computador.png -->
- **As fotos que mudaram de lugar são reencontradas.** Se você levou a pasta de fotos para um SSD
  externo ou outra pasta, o Lamina avisa ao abrir o álbum qual pasta sumiu. Clique em "Mostrar
  onde está…", aponte a pasta nova uma vez, e as fotos voltam sozinhas, mesmo com milhares. Com o
  disco desconectado, ele avisa; conecte o disco e clique em "Tentar de novo". Se você renomear ou
  mover a pasta com o álbum aberto, o Lamina percebe em segundos, diz o que aconteceu e traz as
  fotos com um clique em "Usar o lugar novo". Experimente: com o álbum aberto, renomeie a pasta
  das fotos no Explorador e volte para o Lamina.
  <!-- imagem: reencontrar-fotos.png; comando: arquivo.procurar-fotos -->
- **Fotos de uma lâmina para outra pela Sequência.** Na faixa Sequência, arraste uma foto para
  outra lâmina ou para outra posição: uma linha azul mostra onde ela vai entrar, e as lâminas que
  mudam são refeitas sozinhas. Esc desiste. Experimente: arraste uma foto da lâmina 1 para depois
  do corte da lâmina 2.
  <!-- imagem: fotos-na-sequencia.png -->
- **As setas ↑ e ↓ trocam o layout, e ← e → passam de lâmina.** As setas para cima e para baixo
  trocam o layout da lâmina inteira; as setas para os lados vão para a próxima lâmina e para a
  anterior, como o Page Down e o Page Up, também com a faixa de layouts aberta. A troca do layout
  de uma página só saiu do teclado e do menu Layout. No modo organizar, as setas continuam movendo
  os quadros. Experimente: aperte ↓ para trocar o layout e → para ir à próxima lâmina.
- **Tirar uma foto refaz o layout.** Com Delete, a foto sai junto com o quadro, e a página ganha a
  melhor arrumação para as fotos que ficaram, sem buraco vazio. Experimente: selecione uma foto
  numa lâmina com três e aperte Delete.
  <!-- imagem: tirar-foto-refaz.png -->
- **Remover fotografias do álbum e achar o arquivo.** Clique com o botão direito numa foto da
  faixa Fotografias ou da lâmina: "Remover fotografia do álbum" tira a foto do álbum, e na faixa
  "Mostrar no Explorador" (no Mac, "Mostrar no Finder") abre a pasta com o arquivo já selecionado.
  Com a grade em foco, Delete faz o mesmo. Se a foto estiver numa lâmina, o Lamina pergunta antes e refaz a lâmina. O arquivo nunca é apagado do computador,
  e Ctrl+Z desfaz tudo. Experimente: clique com o botão direito numa foto da faixa Fotografias.
- **Escolher o tamanho do álbum ficou mais simples.** No álbum novo, o tamanho do último álbum já
  vem marcado. Os três formatos aparecem como o álbum fechado e, embaixo, a lâmina aberta do
  tamanho escolhido, com um resumo de uma linha (tamanho, páginas, DPI e sangria). Os nomes são a
  medida, como 30x30cm e 20x15cm. Dá para escolher a encadernadora numa lista com busca, e o
  Personalizado ficou na horizontal, com os números da gráfica em "Ajustes da gráfica". Experimente:
  crie um álbum novo.
  <!-- comando: arquivo.novo -->
- **Editar os textos que já estão na lâmina.** Um clique num texto mostra o campo dele na aba
  Quadro, mesmo com o painel escondido, e o texto fica sempre por cima das fotos. "Editar texto"
  também está no menu Lâmina e no botão direito. Experimente: clique num texto do álbum de exemplo
  e escreva.
  <!-- comando: lamina.editar-texto -->
- **Limpar as lâminas de uma vez.** No menu Lâmina, "Tirar as fotos de todas as lâminas…" deixa os
  quadros vazios para diagramar de novo, e "Apagar todas as lâminas…" deixa o álbum sem lâminas;
  as fotos continuam importadas, e Ctrl+Z desfaz. Experimente: abra o menu Lâmina.
- **Sair pelo menu Arquivo.** Arquivo → Sair (Ctrl+Q; no Mac, Cmd+Q) fecha o Lamina, perguntando
  antes se quer salvar. Experimente: abra o menu Arquivo.
- **Setas nos campos de número.** Em qualquer campo de número (medidas, DPI, páginas, posição do
  quadro, fonte, ângulo, escala), ↑ e ↓ sobem e descem o valor, e com Shift andam de dez em dez.
  Experimente: selecione uma foto, clique no ângulo e aperte ↑.
- **O painel da direita na altura toda.** O painel desce até o fim da janela, e as faixas de baixo
  ficam ao lado dele. Experimente: abra um álbum e veja o painel da direita.
- **Botões de girar menores.** Girar 90°, ajustar 0,1° e voltar a 0° viraram ícones pequenos, numa
  linha só ao lado do ângulo, cada um com o balão do que faz. Experimente: selecione uma foto e
  passe o mouse nos ícones de girar.
- **Tamanhos da ProAlbuns.** Os 14 álbuns da tabela da ProAlbuns entraram, dos quadrados de
  15x15cm a 30x30cm aos horizontais de até 45x30cm, com a sangria que ela pede. Eles aparecem com a
  encadernadora ProAlbuns escolhida; em "Tamanhos padrão" ficam os do Lamina. Experimente: crie um
  álbum novo e escolha a encadernadora ProAlbuns.
- **Controle por IA mais certeiro.** A IA monta a primeira lâmina de um álbum em branco, dá nome ao
  álbum novo e troca o nome dele, mostra quanto cada sugestão de layout preenche, e explica por que
  uma importação ficou vazia. Experimente: peça à IA para criar um álbum com um nome.

## [0.1.0-beta.6] - 2026-10-28

Esta versão corrige o Lamina que fechava sozinho, guarda uma cópia de segurança do trabalho e traz temperatura e matiz, controles deslizantes, lâminas que mudam de lugar arrastando e uma barra única no modo organizar.

- **Temperatura e matiz da foto.** Dois controles novos na seção Foto: a temperatura deixa a foto
  mais quente (amarelada) ou mais fria (azulada), e o matiz puxa para o magenta ou para o verde. A
  cor vale em todos os quadros onde a foto aparece e sai igual na exportação; clique duplo no
  controle volta ao normal. Experimente: selecione uma foto e arraste a Temperatura para a direita.
  <!-- imagem: temperatura-e-matiz.png -->
- **Girar e escala com controles deslizantes.** A foto gira de −180° a 180°, com os botões −90° e
  +90°, e a escala tem um controle de 100% a 800%, fino perto de 100%. No modo organizar, o zoom da
  lâmina também ganhou um controle. Experimente: selecione uma foto e clique em +90°.
  <!-- imagem: girar-e-escala.png -->
- **As lâminas mudam de lugar arrastando na faixa.** Na faixa Lâminas, aperte uma lâmina e arraste:
  ela sai do lugar e segue o mouse, as outras abrem espaço, e ao soltar ela entra no vão. A faixa
  rola sozinha perto das bordas, e Esc desiste. Experimente: arraste a lâmina 2 para depois da 4.
  <!-- imagem: reordenar-laminas.png -->
- **As faixas de baixo com um botão só.** O botão com o desenho da janela, no canto de cima,
  esconde e mostra as faixas Lâminas, Sequência e Fotografias de uma vez (Alt+0), e lembra quais
  estavam abertas; um clique no nome de cada faixa recolhe só ela. A faixa Lâminas agora aparece
  sempre, e a "linha do tempo" passou a se chamar Sequência. O painel da direita fica mais largo ou
  mais estreito arrastando a borda esquerda dele. Experimente: clique no botão das faixas de baixo.
  <!-- imagem: faixas-de-baixo.png; comando: ver.faixas -->
- **Uma barra só no modo organizar.** As ferramentas, o zoom, Alinhar, Igualar, Distribuir e a
  posição e o tamanho do quadro ficam numa barra em cima da lâmina, e nada flutua mais por cima
  dela. Alinhar e Igualar acendem com dois quadros selecionados, e Distribuir com três.
  Experimente: entre no modo organizar e selecione dois quadros com Ctrl+clique.
  <!-- imagem: barra-organizar.png; comando: lamina.organizar -->
- **Trocar o nome do álbum.** Clique duas vezes no nome do álbum, no canto de cima à esquerda,
  digite o nome novo e aperte Enter; Esc desiste e Ctrl+Z volta o nome de antes. O arquivo continua
  com o mesmo nome. Experimente: clique duas vezes no nome do álbum de exemplo.
  <!-- imagem: renomear-album.png; comando: arquivo.renomear -->
- **A janela maximiza de primeira no Windows.** O Lamina abre ocupando a tela toda, e maximizar
  pelo botão, pelo clique duplo no título ou por Win+↑ funciona na primeira vez, sem a lâmina
  demorar para crescer. Experimente: restaure a janela e maximize de novo.
- **As miniaturas dos álbuns recentes não somem.** Uma foto apagada do disco não deixa mais o cartão
  da tela inicial sem miniatura: o quadro dela aparece cinza e o resto da lâmina sai normal.
  Experimente: volte ao Início com Ctrl+W e veja os cartões.
- **O Lamina não fecha mais sozinho ao diagramar.** Criar lâminas arrastando fotos podia fechar o
  Lamina depois de alguns minutos, principalmente no Mac; a conta que causava isso foi corrigida, e
  as janelas de abrir, salvar e importar agora ficam presas à janela do Lamina. Experimente:
  arraste várias fotos para o "+ Lâmina nova", uma de cada vez, e siga diagramando.
- **Uma cópia de segurança do trabalho não salvo.** Enquanto você diagrama, o Lamina guarda uma
  cópia do álbum a cada minuto. Se ele fechar sem salvar, na próxima abertura ele pergunta se você
  quer recuperar, e o álbum volta na lâmina em que você estava. O seu arquivo só muda quando você
  salva. Experimente: faça uma alteração e salve com Ctrl+S; a cópia some sozinha.
- **A barra de cima de cada lâmina fica parada sob o mouse.** Os botões Organizar, Layouts,
  Espelhar e Texto e a alça agora dão para clicar, e a barra espera meio segundo antes de sumir
  quando o mouse sai. Experimente: passe o mouse sobre a lâmina, suba até a barra e clique no
  lápis.

## [0.1.0-beta.5] - 2026-10-22

Esta versão põe as lâminas lado a lado, traz a faixa de layouts, o painel de fotos em grade e o álbum que começa em branco, e corrige o Lamina que fechava no Mac ao importar muitas fotos.

- **Os álbuns recentes inteiros, com a primeira lâmina.** Na tela inicial, cada álbum aparece num
  cartão completo, com a primeira lâmina, o nome, quando foi aberto e quantas lâminas e fotos tem;
  um álbum ainda sem lâminas aparece como um álbum em branco com o nome. Experimente: abra um
  álbum, feche com Ctrl+W e veja o cartão dele na tela inicial.
- **As lâminas lado a lado.** As lâminas vizinhas aparecem dos lados da que você está editando, e a
  roda do mouse ou dois dedos no touchpad passeiam pelo álbum de lado. Um clique numa vizinha a
  traz para o meio; passando o mouse, aparecem os atalhos dela e a alça para mudar a lâmina de
  lugar. Experimente: role a roda do mouse sobre a lâmina e clique na vizinha da direita.
  <!-- imagem: rolo.png -->
- **Fotos de uma lâmina para outra.** Arraste a foto de um quadro para outra lâmina: num quadro
  vazio ela entra, num quadro com foto as duas trocam de lugar, e fora dos quadros ela entra como
  uma foto a mais e a lâmina se rearruma. O quadro de onde ela saiu fica vazio, e um Ctrl+Z desfaz
  nas duas lâminas. Experimente: arraste uma foto da lâmina para um quadro da vizinha ao lado.
  <!-- imagem: fotos-entre-laminas.png -->
- **A linha do tempo acompanha você.** As fotos da lâmina em que você está ficam destacadas e no
  meio da linha do tempo, e um clique numa foto leva à lâmina dela. Experimente: passe para a
  próxima lâmina com Page Down e clique numa foto da linha do tempo.
  <!-- imagem: linha-do-tempo.png -->
- **Faixa de layouts.** Aperte L (ou o botão Layouts sobre a lâmina) e os layouts descem numa
  faixa por cima da lâmina; pare o mouse num deles e a lâmina já mostra as fotos nos lugares novos,
  sem gravar nada. Clique para ficar com ele; Esc ou um clique fora fecha sem mudar nada.
  Experimente: aperte L e passe o mouse pelos layouts.
  <!-- imagem: faixa-de-layouts.png; comando: ver.faixa-layouts -->
- **Painel de fotos em grade.** O painel mostra várias fileiras e rola para baixo; o zoom do
  cabeçalho (ou Ctrl+roda) deixa as miniaturas menores ou maiores, a divisória dá mais altura ao
  painel e um retângulo arrastado no vão entre as fotos seleciona várias de uma vez. Experimente:
  arraste um retângulo entre as fotos e veja quantas foram selecionadas.
  <!-- imagem: painel-de-fotos.png -->
- **O álbum começa em branco.** O Novo álbum abre com todas as fotos no painel e nenhuma lâmina:
  você monta aos poucos, soltando as fotos na lâmina vazia. Quer tudo de uma vez? "Montar o
  álbum…", no cabeçalho do painel de fotos, monta as fotos que sobraram, e um Ctrl+Z desfaz tudo.
  Experimente: crie um álbum com uma pasta de fotos e solte três fotos na lâmina vazia.
  <!-- imagem: album-em-branco.png; comando: lamina.montar-album -->
- **Muitas fotos sem travar.** Importar 1.000 fotos de uma vez não fecha mais o Lamina: ele lê
  poucas fotos por vez, usa bem menos memória e as miniaturas vão aparecendo sem travar a janela.
  Experimente: Arquivo → "Importar fotos…" e escolha uma pasta grande.
  <!-- imagem: muitas-fotos.png; comando: arquivo.importar -->
- **Janela enxuta.** A barra de cima ficou só com o essencial, e o painel da direita começa
  escondido, deixando a lâmina maior; ele aparece sozinho quando você ajusta uma foto ou escreve um
  texto. O quadro vazio ganhou um X na tela, que não sai na exportação. Experimente: clique em
  Painel para mostrar ou esconder; o Lamina lembra a escolha.
  <!-- imagem: janela-enxuta.png; comando: ver.painel -->
- **Atalhos do teclado.** Ajuda → "Atalhos do teclado…" mostra todos os atalhos e os gestos do
  mouse, com busca. Experimente: aperte F1 e procure “trocar”.
  <!-- imagem: atalhos.png; comando: ajuda.atalhos -->
- **Lupa e tamanho real no modo organizar.** A lupa (Z) aproxima no ponto clicado, até 8×; o 1:1
  mostra a lâmina no tamanho de verdade, calibrado com um cartão de banco, e Ajustar (0) volta à
  lâmina inteira. Cada botão da paleta diz o que faz e a tecla. Experimente: aperte O para
  organizar a lâmina, depois Z, e clique num rosto.
  <!-- imagem: zoom.png; comando: lamina.organizar -->
- **Opacidade, borda e cantos da foto.** Com uma foto clicada, a seção Foto ganhou opacidade,
  borda, cor da borda e cantos, que mudam a lâmina na hora; a foto translúcida deixa ver o fundo, e
  o JPEG e o PDF saem iguais à tela. Experimente: clique numa foto sobre um fundo colorido e leve a
  opacidade para 50%.
  <!-- imagem: opacidade.png -->
- **Clique duplo volta ao neutro.** Nos controles de endireitar, brilho e contraste da foto, dois
  cliques no seletor levam o valor de volta ao zero, e um Ctrl+Z desfaz só isso. Experimente: em
  "Ajustar a foto…", arraste o brilho e dê dois cliques no seletor.
  <!-- imagem: seletor-neutro.png; comando: foto.ajustar -->
- **No Mac, o Lamina na pasta Aplicativos.** Instalado, o Lamina fica na pasta Aplicativos, como os
  outros programas, e dois cliques num arquivo .lamina abrem o álbum, com o Lamina aberto ou
  fechado. Experimente: no Finder, dê dois cliques num álbum .lamina.
  <!-- imagem: mac.png -->
- **O que há de novo.** Depois de atualizar, o Lamina mostra o que mudou desde a sua versão, com o
  que experimentar em cada novidade, numa animação curta. Experimente: Ajuda → "O que há de novo…".
  <!-- imagem: novidades.png; comando: ajuda.novidades -->

## [0.1.0-beta.4] - 2026-10-20

Esta é a versão da primeira rodada de testes com fotógrafos.

- **Tela inicial com os seus álbuns.** Os últimos álbuns aparecem em cartões com miniatura, e um
  clique abre o álbum na lâmina em que você parou. Dá para fixar os favoritos no topo; Ctrl+W ou o
  botão Início voltam para essa tela.
- **Novo álbum em três passos.** Escolha o tamanho (formatos desenhados, com os tamanhos de
  mercado, ou medidas próprias em mm, cm ou polegadas), depois como as fotos entram (cortar nada,
  pouco ou à vontade, com a cor do fundo e da borda num seletor) e por fim as fotos e onde salvar.
  O álbum já é gravado na pasta e dá para começar sem fotos.
- **Movimento.** Trocar o layout, espelhar, trocar fotos e desfazer mostram cada foto deslizando
  para o lugar novo, e ir para outra lâmina desliza na direção certa. Prefere sem animação?
  Visualizar → "Reduzir movimento".
- **Mais rápido.** Cada mudança aparece na tela em menos de 40 milésimos de segundo, e as fotos
  ficam nítidas sem travar a navegação.
- **Arrastar com retorno.** Arrastar uma foto mostra a parte dela que está no quadro, acende o
  quadro de destino e a foto "pousa" ao soltar; reordenar lâminas abre espaço entre as vizinhas.
- **Ajustes da foto.** Endireite uma foto torta com precisão de 0,1° (até 45°), com a grade de
  referência, e ajuste brilho, contraste e preto e branco. A foto nunca mostra canto vazio ao
  girar e sai igual na exportação. Clique direito na foto → "Ajustar a foto…"; "Restaurar a foto"
  volta ao original.
- **Painel Detalhes.** A antiga aba Info mostra o álbum quando nada está selecionado e, com uma
  foto, os dados da câmera (velocidade, abertura, ISO e lente). Alt+4 esconde o painel e dá mais
  espaço para a lâmina.
- **Organizar a lâmina à mão.** Dois cliques fora dos quadros (ou a tecla O) abrem a lâmina em
  destaque: selecione vários quadros, mova, amplie até sangrar, alinhe, iguale e distribua, com
  réguas, zoom e o aviso "= 9 cm" quando as medidas batem. Esc conclui.
- **Importar fotos num álbum aberto.** Arquivo → "Importar fotos…" (Ctrl+I), o botão "+ Fotos" ou
  arrastar fotos e pastas do Explorador para a janela. Fotos repetidas não entram duas vezes, e
  Ctrl+Z desfaz.
- **Soltar fotos numa lâmina.** Arraste fotos da faixa para o "+ Lâmina nova", entre duas lâminas
  ou para uma lâmina pronta, e o Lamina monta o layout com elas.
- **Programa menor.** O instalador ficou mais leve, e as exportações saem iguais.
- **Atenção:** álbuns salvos nesta versão não abrem nas betas anteriores. Os álbuns antigos abrem
  normalmente aqui.
- **Experimente sem medo.** Na tela de boas-vindas, "Experimentar com o álbum de exemplo" abre um
  álbum pronto, com fotos livres de uma viagem. Mexa à vontade: ele é uma cópia só sua.
- **Mande sugestões e problemas sem criar conta.** Ajuda → "Enviar sugestão ou problema…" abre um
  formulário curto no navegador, já com a versão do Lamina. Se algo der errado, Ajuda → "Abrir
  pasta de registros" mostra o arquivo para anexar. O Lamina não envia nada sozinho.
- **Erros que dá para entender.** Quando algo dá errado, a mensagem diz o que aconteceu e o que
  fazer agora. O texto técnico fica em "Mostrar detalhes".
- **Nada de tela travada.** Se uma tarefa em segundo plano falhar, o Lamina volta a responder e
  avisa, em vez de ficar parado em "Exportando…".

## [0.1.0-beta.3] - 2026-10-19

- **O Lamina no Claude Desktop.** Baixe o `Lamina-Windows.mcpb` (ou o `Lamina-macOS.mcpb`) desta
  página e dê dois cliques: o Claude passa a abrir os seus álbuns, apontar os problemas de
  impressão, trocar layouts, fotos, recortes, textos e a aparência, e exportar para a gráfica.
  Você pede em português comum. Cada mudança dele aparece como "IA: …" e pode ser desfeita, e o
  álbum só é salvo quando você pede.
- **Suas fotos e a LGPD.** Com "Permitir que a IA veja as fotos" ligada, as prévias e as
  miniaturas das fotos dos seus clientes vão para o provedor da IA (a Anthropic, no Claude).
  Desligue essa opção, nas configurações da extensão, se o contrato com o cliente pedir: o Claude
  continua trabalhando só com os dados das fotos. Mais detalhes na seção "Usar com o Claude
  Desktop" do README do Lamina.
- O pacote ainda não tem assinatura digital: o Claude Desktop pode mostrar um aviso ao instalar.
- No Mac, o pacote ainda não foi testado num computador de verdade. Se der problema, conte para
  a gente.

## [0.1.0-beta.2] - 2026-10-19

- A tela Sobre mostra só o Lamina.
- Versão para conferir a atualização automática a partir da 0.1.0-beta.1.

## [0.1.0-beta.1] - 2026-10-19

Primeira versão de teste do Lamina, para os testadores.

- Álbum automático a partir de uma pasta de fotos, com troca de layouts, recorte, texto, modelos
  e presets de impressão.
- Exportação em JPEG, TIFF e PDF/X-4 para a gráfica, com a conferência antes de exportar.
- Instalador para Windows, Mac e Linux, e instalação pelo terminal sem o aviso de segurança.
- Atualização automática: o Lamina avisa quando há versão nova e se atualiza sozinho.
- Duplo clique num álbum `.lamina` abre o Lamina (Windows e Linux).
