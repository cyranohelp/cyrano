---
title: "Política de privacidade"
description:
  "Para onde vão o seu ecrã, a sua voz e os seus dados quando usa o Cyrano, em
  resumo e em detalhe."
updated: "Dezembro de 2026"
heading: "A sua privacidade"
aiSupport:
  heading: "Quando pede ajuda ao Cyrano"
  diagram:
    computer: "O seu computador"
    aiProvider: "O seu fornecedor de IA"
    aiProviders: "OpenAI ou Google Gemini"
    toAiProvider:
      screenshots: "Capturas de ecrã"
      voice: "Voz"
      memory: "Memória"
      accessibleName:
        "Do seu computador para o seu fornecedor de IA: capturas de ecrã, voz e
        memória"
    facts:
      when: "Só enquanto pede ajuda."
      where: "Nada chega até nós."
  questions:
    - question: "O Cyrano vê o meu ecrã?"
      answer:
        "Só enquanto lhe pede ajuda. Olha para o seu ecrã para encontrar o passo
        seguinte, e deixa de olhar quando termina. No resto do tempo, a menos
        que atenda a chamada de um ajudante, não olha nem ouve."
    - question: "Quem vê o que mostro e digo?"
      answer:
        "Só o fornecedor de IA que escolheu, OpenAI ou Google Gemini, com a sua
        própria chave. Vai diretamente do seu computador para ele, e nunca chega
        até nós."
    - question: "O fornecedor de IA guarda-o?"
      answer:
        "Quando termina, o Cyrano apaga a conversa da OpenAI. O Gemini não
        guarda nenhuma conversa para apagar, mas no plano gratuito do Gemini, a
        Google pode, consoante o sítio onde vive, usar o que envia para melhorar
        os produtos da Google; num plano pago, não. O que mais guardarem do lado
        deles, como registos, depende dos termos deles."
    - question: "De que se lembra o Cyrano?"
      answer:
        "Do que pediu e de como correu, durante 7 dias, para o perceber melhor
        da próxima vez. Esta memória fica no seu computador e só vai para o
        fornecedor de IA quando volta a pedir ajuda. Nas definições pode mudar
        quanto tempo dura, desativá-la ou fazer o Cyrano esquecer tudo."
    - question: "O Cyrano pode clicar ou escrever por mim?"
      answer: "Não. Mostra-lhe onde clicar, e é você que clica."
remoteSupport:
  heading: "Quando um ajudante lhe liga"
  diagram:
    relayServer: "O nosso servidor de retransmissão"
    relayServerRole: "Estabelece a chamada, *não consegue* ler as mensagens"
    helperCall:
      label: "Liga"
      accessibleName:
        "Do seu ajudante para o nosso servidor de retransmissão: a chamada"
    ring:
      label: "Toca"
      accessibleName:
        "Do nosso servidor de retransmissão para o seu computador: a chamada
        toca"
    screenAndVoice:
      screen: "O seu ecrã"
      conjunction: "e"
      voice: "a sua voz"
      accessibleName:
        "Do seu computador para o seu ajudante: o seu ecrã e a sua voz,
        encriptados"
    voiceAndPointer:
      voice: "A voz do ajudante"
      conjunction: "e"
      pointer: "o ponteiro"
      accessibleName:
        "Do seu ajudante para o seu computador: a voz e o ponteiro do ajudante,
        encriptados"
    computer: "O seu computador"
    helper: "O seu ajudante"
    facts:
      when: "Só depois de atender"
      how: "Encriptado"
      where: "Nunca pelo nosso servidor"
  questions:
    - question: "Quem me pode ligar?"
      answer:
        "Só as pessoas que adicionou como ajudantes: cada uma escreveu um código
        que o seu computador lhe mostrou. Mais ninguém lhe pode ligar, nem mesmo
        nós."
    - question: "Um ajudante pode ver o meu ecrã sem eu saber?"
      answer:
        "Não. A chamada do ajudante toca, e nada é partilhado até atender.
        Depois, o ajudante vê o seu ecrã e ouve a sua voz, e pode apontar para
        as coisas, mas não pode clicar nem escrever. Pode desligar a qualquer
        momento."
    - question: "A chamada passa pelos vossos servidores?"
      answer:
        "Não. O seu ecrã e a sua voz vão diretamente do seu computador para o do
        seu ajudante, encriptados, e ninguém os grava. O nosso servidor de
        retransmissão só faz tocar a chamada e liga-vos, com mensagens seladas
        que não consegue ler."
detailsHeading: "Os detalhes"
---

### Quem é responsável

O Cyrano é desenvolvido por Paolo Scanferla, com o nome floor 0, em Vilnius,
Lituânia. Nas palavras do RGPD, a lei de proteção de dados da União Europeia, a
responsabilidade pelo tratamento dos dados pessoais que esta política descreve
cabe a Paolo Scanferla. Para qualquer pergunta sobre os seus dados, ou para
exercer os seus direitos, escreva para
[privacy@cyrano.help](mailto:privacy@cyrano.help).

<!-- TO CONFIRM: when floor 0 is registered as a company, in January 2027, name it here as the controller, with its legal form, company code and postal address. -->

### O que nunca chega até nós

O Cyrano não tem contas, e nenhum servidor nosso recebe os seus pedidos. O que
mostra e diz quando pede ajuda vai do seu computador para o seu fornecedor de
IA, e uma sessão de ajuda à distância vai do seu computador para o do seu
ajudante: nada disso passa por nós. Aquilo de que o Cyrano se lembra, os nomes e
as fotos dos seus ajudantes, a chave do seu fornecedor de IA e as suas
definições ficam no seu computador. Tal como o registo do que a app fez, que
nunca contém o que disse ou mostrou.

### O seu fornecedor de IA

Quando pede ajuda, a app envia as suas capturas de ecrã, a sua voz, as suas
perguntas e aquilo de que se lembra para o fornecedor de IA que escolheu, OpenAI
ou Google, com a sua própria chave. É uma empresa que escolheu e com a qual tem
o seu próprio acordo: trata o que envia segundo os termos e a política de
privacidade dessa empresa, não os nossos. Quando termina, a app apaga a conversa
que a OpenAI guarda. O Gemini não guarda nenhuma conversa para apagar. No plano
gratuito do Gemini, a Google pode usar o que envia para melhorar os produtos da
Google, a menos que viva no Espaço Económico Europeu, na Suíça ou no Reino
Unido; aí, e num plano pago, não o faz.

### Ajuda à distância

Para adicionar um ajudante, o seu computador mostra um código que o ajudante
escreve na aplicação web support.cyrano.help. Assim, o browser do ajudante
recebe uma chave que só o seu computador e o do ajudante têm. Com ela vão o seu
nome e, se escolheu uma, a sua foto, que a aplicação web mostra ao ajudante;
voltam a ir sempre que atende uma chamada do ajudante.

Enquanto o Cyrano está a funcionar, mantém-se ligado ao nosso servidor de
retransmissão, uma vez por cada ajudante, para que os seus ajudantes lhe possam
ligar. O servidor de retransmissão passa a chave, as chamadas e as mensagens que
iniciam uma sessão de ajuda à distância, tudo selado, de modo que não o consegue
ler. Consegue saber que o Cyrano está a funcionar, mas não quem é, e não regista
nenhum endereço IP. Guarda o que precisa para passar as mensagens durante
algumas horas, embora a base de dados do servidor possa demorar mais alguns dias
a apagá-lo. Guarda também um registo dos erros do servidor, sem nenhuma mensagem
nem endereço IP, durante um mês.

Durante uma sessão de ajuda à distância, o seu ecrã (o principal, se tiver
vários), a sua voz, e a voz e o ponteiro do seu ajudante vão diretamente entre o
seu computador e o do ajudante, encriptados, e ninguém os grava. Para
encontrarem o caminho um até ao outro, os dois computadores perguntam primeiro a
servidores públicos da Google e da Cloudflare, chamados servidores STUN, qual é
o seu próprio endereço na internet. Esses servidores veem o endereço IP de cada
computador. Depois, os dois computadores ligam-se diretamente, por isso cada um
vê também o endereço IP do outro.

### Para os ajudantes

Se ajuda alguém com o Cyrano, a aplicação web support.cyrano.help guarda no seu
dispositivo apenas os nomes das pessoas que ajuda e as fotos delas, no
armazenamento do seu browser até as remover, e se fechou as dicas da aplicação.
Cada chave fica no seu gestor de palavras-passe, se a guardou lá. As suas
chamadas e as sessões de ajuda à distância funcionam como descrito acima: a sua
voz e aquilo para que aponta vão diretamente para o computador delas,
encriptados, e o seu browser pergunta o próprio endereço aos mesmos servidores
STUN. O nome e a foto que essas pessoas lhe atribuíram ficam no computador
delas. Não guardamos nenhum registo das visitas à aplicação web.

### Atualizações

Num Mac, a app consulta o nosso site uma vez por hora à procura de uma versão
mais recente. No Linux, o pacote que instalou adiciona o nosso repositório ao
seu sistema, que o consulta sempre que procura atualizações. Contamos estas
consultas como visitas ao site, mais abaixo; a consulta de um Mac também nos diz
a versão da app.

### Este site

O site não usa cookies, rastreamento nem anúncios. Por cada página ou ficheiro
que obtém dele, transferências incluídas, guardamos a data e a hora, a página, a
página que levou até ela, o que o seu browser diz sobre si próprio (como o nome
do browser e o sistema operativo) e o seu país, mas nunca o seu endereço IP. Só
os usamos para contar visitas e transferências, e guardamo-los durante um ano.
Se fechar a sugestão do site de outra língua, o seu browser lembra-se disso;
isso nunca sai do seu browser.

### A lista de espera do Windows

Se deixar o seu email para saber quando o Cyrano funcionar no Windows,
guardamo-lo, com a língua da página, apenas para lhe escrever uma vez, quando
isso acontecer, e depois apagamo-lo. Todas as manhãs, os endereços do dia
são-nos enviados por email e apagados do servidor; ficam na nossa caixa de
correio até lhe termos escrito. Deixá-lo depende de si, e pode pedir-nos para o
apagar a qualquer momento.

### Os emails que nos escreve

Se nos escrever, guardamos o seu email para lhe responder e tratar do que nos
pede.

<!-- TO CONFIRM: how long emails to us, and the waiting list's emails, are kept, and who hosts the mailbox that receives them, to name under "Who else handles it". -->

### Porque os temos, e durante quanto tempo

- **Contagens de visitas e transferências, e consultas de atualizações**: para
  ver como o site e a app são usados, e que versões ainda estão em uso. A lei
  permite-o como interesse legítimo nosso, já que nada disso nos diz quem é.
  Guardadas durante um ano.
- **A ligação ao servidor de retransmissão**: para que os seus ajudantes lhe
  possam ligar, o serviço que pediu ao adicioná-los. Guardada algumas horas.
- **O seu email na lista de espera**: porque nos pediu para lhe escrever, ou
  seja, com o seu consentimento. Guardado até lhe termos escrito.
- **Os emails que nos escreve**: para lhe responder, como interesse legítimo
  nosso, ou porque a lei o exige quando exerce os seus direitos.

<!-- TO CONFIRM: the legal basis chosen for each: legitimate interest for the counts and update checks, the performance of a contract for the relay server's connection, consent for the waiting list, and legitimate interest or a legal obligation for emails. -->

Nunca vendemos os seus dados nem os usamos para publicidade, e não tomamos
decisões automatizadas sobre si.

### Quem mais os trata

A Amazon Web Services (AWS) gere para nós o site, o servidor de retransmissão e
a lista de espera, nos seus centros de dados de Estocolmo, na Suécia, na União
Europeia. A sua rede responde a cada visita ao site e à aplicação web dos
ajudantes a partir do local mais próximo de si, que pode ficar fora da União
Europeia. A AWS trata os seus dados apenas segundo as nossas instruções.

<!-- TO CONFIRM: the AWS company that the data processing agreement is with, and the safeguards, such as the standard contractual clauses, for what CloudFront handles outside the European Union. -->

### Os seus direitos

Pode pedir-nos que lhe mostremos os dados que temos sobre si, que os corrijamos,
que os apaguemos, que limitemos o que fazemos com eles, que deixemos de os usar
ou que lhos entreguemos num formato que possa levar para outro lado. Quando os
temos com o seu consentimento, pode retirá-lo a qualquer momento. Escreva para
[privacy@cyrano.help](mailto:privacy@cyrano.help): respondemos no prazo de um
mês. As contagens de visitas não contêm nada que nos diga quais são as suas, por
isso não conseguimos encontrar as suas para lhas mostrar ou apagar.

Se achar que tratámos mal os seus dados, pode apresentar queixa à Inspeção
Estatal de Proteção de Dados da Lituânia (Valstybinė duomenų apsaugos
inspekcija, VDAI), em [vdai.lrv.lt](https://vdai.lrv.lt), ou à autoridade de
proteção de dados do país da UE onde vive.

### Alterações a esta política

Quando alteramos esta política, alteramo-la nesta página, com a data no topo.

<!-- TO CONFIRM: whether changes are announced in any other way, such as an email to the waiting list. -->
