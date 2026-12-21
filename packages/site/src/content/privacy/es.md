---
title: "Política de privacidad"
description:
  "Adónde van tu pantalla, tu voz y tus datos cuando usas Cyrano, en resumen y
  en detalle."
updated: "Diciembre de 2026"
heading: "Tu privacidad"
aiSupport:
  heading: "Cuando pides ayuda a Cyrano"
  diagram:
    computer: "Tu ordenador"
    aiProvider: "Tu proveedor de IA"
    aiProviders: "OpenAI o Google Gemini"
    toAiProvider:
      screenshots: "Capturas de pantalla"
      voice: "Voz"
      memory: "Memoria"
      accessibleName:
        "De tu ordenador a tu proveedor de IA: capturas de pantalla, voz y
        memoria"
    facts:
      when: "Solo mientras pides ayuda."
      where: "Nada llega a nosotros."
  questions:
    - question: "¿Cyrano mira mi pantalla?"
      answer:
        "Solo mientras le pides ayuda. Mira tu pantalla para encontrar el
        siguiente paso, y deja de mirar cuando terminas. El resto del tiempo,
        salvo que contestes la llamada de un ayudante, no mira ni escucha."
    - question: "¿Quién ve lo que muestro y digo?"
      answer:
        "Solo el proveedor de IA que elegiste, OpenAI o Google Gemini, con tu
        propia clave. Va directamente de tu ordenador a él, y nunca llega a
        nosotros."
    - question: "¿El proveedor de IA lo guarda?"
      answer:
        "Cuando terminas, Cyrano borra la conversación de OpenAI. Gemini no
        guarda ninguna conversación que borrar, pero en el plan gratuito de
        Gemini, Google puede, según dónde vivas, usar lo que envías para mejorar
        sus productos; en un plan de pago, no. Lo demás que guarden por su
        parte, como registros, depende de sus propias condiciones."
    - question: "¿Qué recuerda Cyrano?"
      answer:
        "Lo que pediste y cómo fue, durante 7 días, para entenderte mejor la
        próxima vez. Esta memoria se queda en tu ordenador y va al proveedor de
        IA solo cuando vuelves a pedir ayuda. En los ajustes puedes cambiar
        cuánto dura, desactivarla o hacer que Cyrano lo olvide todo."
    - question: "¿Puede Cyrano hacer clic o escribir por mí?"
      answer: "No. Te muestra dónde hacer clic, y lo haces tú."
remoteSupport:
  heading: "Cuando te llama un ayudante"
  diagram:
    relayServer: "Nuestro servidor de retransmisión"
    relayServerRole: "Conecta la llamada, *no puede* leer los mensajes"
    helperCall:
      label: "Llama"
      accessibleName:
        "De tu ayudante a nuestro servidor de retransmisión: la llamada"
    ring:
      label: "Suena"
      accessibleName:
        "De nuestro servidor de retransmisión a tu ordenador: la llamada suena"
    screenAndVoice:
      screen: "Tu pantalla"
      conjunction: "y"
      voice: "tu voz"
      accessibleName:
        "De tu ordenador a tu ayudante: tu pantalla y tu voz, cifradas"
    voiceAndPointer:
      voice: "Su voz"
      conjunction: "y"
      pointer: "su puntero"
      accessibleName:
        "De tu ayudante a tu ordenador: su voz y su puntero, cifrados"
    computer: "Tu ordenador"
    helper: "Tu ayudante"
    facts:
      when: "Solo tras contestar"
      how: "Cifrado"
      where: "Nunca por nuestro servidor"
  questions:
    - question: "¿Quién puede llamarme?"
      answer:
        "Solo las personas que añadiste como ayudantes: cada una escribió un
        código que te mostró tu ordenador. Nadie más puede llamarte, ni siquiera
        nosotros."
    - question: "¿Puede un ayudante ver mi pantalla sin que yo lo sepa?"
      answer:
        "No. Su llamada suena, y no se comparte nada hasta que contestas.
        Entonces ve tu pantalla y te oye, y puede señalar cosas, pero no puede
        hacer clic ni escribir. Puedes colgar en cualquier momento."
    - question: "¿La llamada pasa por vuestros servidores?"
      answer:
        "No. Tu pantalla y tu voz van directamente de tu ordenador al de tu
        ayudante, cifradas, y nadie las graba. Nuestro servidor de retransmisión
        solo hace sonar la llamada y os conecta, con mensajes sellados que no
        puede leer."
detailsHeading: "Los detalles"
---

### Quién es responsable

Cyrano lo desarrolla Paolo Scanferla, con el nombre floor 0, en Vilna, Lituania.
En palabras del RGPD, la ley de protección de datos de la Unión Europea, la
responsabilidad del tratamiento de los datos personales que describe esta
política corresponde a Paolo Scanferla. Para cualquier pregunta sobre tus datos,
o para ejercer tus derechos, escribe a
[privacy@cyrano.help](mailto:privacy@cyrano.help).

<!-- TO CONFIRM: when floor 0 is registered as a company, in January 2027, name it here as the controller, with its legal form, company code and postal address. -->

### Lo que nunca llega a nosotros

Cyrano no tiene cuentas, y ningún servidor nuestro recibe tus peticiones. Lo que
muestras y dices cuando pides ayuda va de tu ordenador a tu proveedor de IA, y
una sesión de asistencia remota va de tu ordenador al de tu ayudante: nada de
eso pasa por nosotros. Lo que Cyrano recuerda, los nombres y las fotos de tus
ayudantes, la clave de tu proveedor de IA y tus ajustes se quedan en tu
ordenador. También el registro de lo que hizo la app, que nunca contiene lo que
dijiste o mostraste.

### Tu proveedor de IA

Cuando pides ayuda, la app envía tus capturas de pantalla, tu voz, tus preguntas
y lo que recuerda al proveedor de IA que elegiste, OpenAI o Google, con tu
propia clave. Es una empresa que elegiste tú y con la que tienes tu propio
acuerdo: trata lo que envías según sus propias condiciones y su política de
privacidad, no las nuestras. Cuando terminas, la app borra la conversación que
guarda OpenAI. Gemini no guarda ninguna conversación que borrar. En el plan
gratuito de Gemini, Google puede usar lo que envías para mejorar sus productos,
salvo que vivas en el Espacio Económico Europeo, Suiza o el Reino Unido; allí, y
en un plan de pago, no lo hace.

### Asistencia remota

Para añadir un ayudante, tu ordenador muestra un código que tu ayudante escribe
en la aplicación web support.cyrano.help. Así su navegador recibe una llave que
solo tienen tu ordenador y el suyo. Con ella van tu nombre y, si elegiste una,
tu foto, que la aplicación web le muestra; vuelven a ir cada vez que contestas
su llamada.

Mientras Cyrano está en marcha, sigue conectado a nuestro servidor de
retransmisión, una vez por cada ayudante, para que tus ayudantes puedan
llamarte. El servidor de retransmisión pasa la llave, las llamadas y los
mensajes que inician una sesión de asistencia remota, todos sellados, de modo
que no puede leerlos. Puede saber que Cyrano está en marcha, pero no quién eres,
y no registra ninguna dirección IP. Guarda lo que necesita para pasar los
mensajes durante unas horas, aunque su base de datos puede tardar unos días más
en borrarlo, y un registro de sus errores, sin ningún mensaje ni dirección IP,
durante un mes.

Durante una sesión de asistencia remota, tu pantalla (la principal, si tienes
varias), tu voz, y la voz y el puntero de tu ayudante van directamente entre tu
ordenador y el suyo, cifrados, y nadie los graba. Para encontrar el camino el
uno hacia el otro, los dos ordenadores preguntan primero a servidores públicos
de Google y Cloudflare, llamados servidores STUN, cuál es su propia dirección en
internet. Esos servidores ven la dirección IP de cada ordenador. Después, los
dos ordenadores se conectan directamente, así que cada uno ve también la
dirección IP del otro.

### Para los ayudantes

Si ayudas a alguien con Cyrano, la aplicación web support.cyrano.help guarda en
tu dispositivo solo los nombres de las personas a las que ayudas y sus fotos, en
el almacenamiento de tu navegador hasta que los quites, y si cerraste sus
indicaciones. Cada llave se queda en tu gestor de contraseñas, si la guardaste
allí. Tus llamadas y las sesiones de asistencia remota funcionan como se
describe más arriba: tu voz y lo que señalas van directamente a su ordenador,
cifrados, y tu navegador pregunta su dirección a los mismos servidores STUN. El
nombre y la foto con los que te añadieron se quedan en su ordenador. No
guardamos ningún registro de las visitas a la aplicación web.

### Actualizaciones

En un Mac, la app consulta nuestro sitio web una vez por hora en busca de una
versión más reciente. En Linux, el paquete que instalaste añade nuestro
repositorio a tu sistema, que lo consulta cada vez que busca actualizaciones.
Contamos estas consultas como visitas al sitio web, más abajo; la consulta de un
Mac también nos dice la versión de la app.

### Este sitio web

El sitio web no usa cookies, ni rastreo, ni anuncios. Por cada página o archivo
que obtienes de él, descargas incluidas, guardamos la fecha y la hora, la
página, la página que enlazó a ella, lo que tu navegador dice de sí mismo (como
su nombre y tu sistema operativo) y tu país, pero nunca tu dirección IP. Solo
los usamos para contar visitas y descargas, y los guardamos durante un año. Si
cierras la sugerencia del sitio web de otro idioma, tu navegador lo recuerda;
eso nunca sale de tu navegador.

### La lista de espera de Windows

Si dejas tu correo para saber cuándo Cyrano funcionará en Windows, lo guardamos,
con el idioma de la página, solo para escribirte una vez, cuando funcione, y
después lo borramos. Cada mañana, las direcciones del día nos llegan por correo
y se borran del servidor; se quedan en nuestro buzón hasta que te hayamos
escrito. Dejarlo depende de ti, y puedes pedirnos que lo borremos en cualquier
momento.

### Los correos que nos escribes

Si nos escribes, guardamos tu correo para contestarte y atender lo que nos
pides.

<!-- TO CONFIRM: how long emails to us, and the waiting list's emails, are kept, and who hosts the mailbox that receives them, to name under "Who else handles it". -->

### Por qué lo tenemos, y durante cuánto tiempo

- **Recuentos de visitas y descargas, y consultas de actualizaciones**: para ver
  cómo se usan el sitio web y la app, y qué versiones siguen en uso. La ley lo
  permite como interés legítimo nuestro, ya que nada de ello nos dice quién
  eres. Se guardan un año.
- **La conexión al servidor de retransmisión**: para que tus ayudantes puedan
  llamarte, el servicio que pediste al añadirlos. Se guarda unas horas.
- **Tu correo en la lista de espera**: porque nos pediste que te escribiéramos,
  es decir, con tu consentimiento. Se guarda hasta que te hayamos escrito.
- **Los correos que nos escribes**: para contestarte, como interés legítimo
  nuestro, o porque la ley lo exige cuando ejerces tus derechos.

<!-- TO CONFIRM: the legal basis chosen for each: legitimate interest for the counts and update checks, the performance of a contract for the relay server's connection, consent for the waiting list, and legitimate interest or a legal obligation for emails. -->

Nunca vendemos tus datos ni los usamos para publicidad, y no tomamos decisiones
automatizadas sobre ti.

### Quién más los trata

Amazon Web Services (AWS) gestiona para nosotros el sitio web, el servidor de
retransmisión y la lista de espera, en sus centros de datos de Estocolmo,
Suecia, en la Unión Europea. Su red responde a cada visita al sitio web y a la
aplicación web de los ayudantes desde el lugar más cercano a ti, que puede estar
fuera de la Unión Europea. AWS trata tus datos solo siguiendo nuestras
instrucciones.

<!-- TO CONFIRM: the AWS company that the data processing agreement is with, and the safeguards, such as the standard contractual clauses, for what CloudFront handles outside the European Union. -->

### Tus derechos

Puedes pedirnos que te mostremos los datos que tenemos sobre ti, que los
corrijamos, que los borremos, que limitemos lo que hacemos con ellos, que
dejemos de usarlos o que te los demos en un formato que puedas llevarte a otro
sitio. Cuando los tenemos con tu consentimiento, puedes retirarlo en cualquier
momento. Escribe a [privacy@cyrano.help](mailto:privacy@cyrano.help):
contestamos en un mes. Los recuentos de visitas no contienen nada que nos diga
cuáles son tuyos, así que no podemos encontrar los tuyos para mostrártelos o
borrarlos.

Si crees que hemos tratado mal tus datos, puedes reclamar ante la Inspección
Estatal de Protección de Datos de Lituania (Valstybinė duomenų apsaugos
inspekcija, VDAI), en [vdai.lrv.lt](https://vdai.lrv.lt), o ante la autoridad de
protección de datos del país de la UE donde vives.

### Cambios en esta política

Cuando cambiamos esta política, la cambiamos en esta página, con la fecha
arriba.

<!-- TO CONFIRM: whether changes are announced in any other way, such as an email to the waiting list. -->
