# PP · v0.1.4

[English](../../../README.md) · [简体中文](../zh-Hans/README.md) · [繁體中文](../zh-Hant/README.md) · **Español** · [Français](../fr/README.md) · [Português](../pt/README.md) · [Deutsch](../de/README.md) · [Русский](../ru/README.md) · [العربية](../ar/README.md) · [فارسی](../fa/README.md) · [Bahasa](../id/README.md) · [日本語](../ja/README.md) · [한국어](../ko/README.md)

Traduce texto y dicta donde ya estás escribiendo. PP vive en la barra de menús y procesa el texto y la voz en tu Mac. No requiere cuenta ni clave de API. Necesitas un Mac con chip de Apple y macOS 27 o posterior. La aplicación ocupa unos 1,4 GB e incluye el modelo de traducción.

[Descargar PP](https://github.com/Sigma711/pp/releases/latest) · [Notas de la versión](CHANGELOG.md)

## Instalación

1. Descarga el archivo `.dmg` desde la página de versiones.
2. Ábrelo y arrastra **PP** a **Aplicaciones**. Después expulsa la imagen de disco en el Finder.
3. Abre PP desde **Aplicaciones**. Verás un gato en la barra de menús.

PP se distribuye con un certificado autofirmado que Apple no considera de confianza. Apple no ha notarizado la aplicación. Si macOS bloquea la apertura, sigue [la guía de Apple](https://support.apple.com/102445) y comprueba el origen de la descarga antes de autorizarla.

## Traducción

- Selecciona texto y elige **Traducir texto seleccionado** en el menú del gato. Si PP pide permiso, ve a **Ajustes → Permisos → Permitir acceso de accesibilidad…**. En apps compatibles también puedes hacer clic secundario sobre el texto y elegir **Servicios → Traducir con PP**.
- Si ya copiaste texto, elige **Traducir el portapapeles**. En **Ajustes → General → Atajo de teclado** puedes asignar y borrar los dos atajos por separado. Al instalar PP, ambos están sin asignar.
- En **Ajustes → Traducción → Idioma de destino** puedes seleccionar un idioma fijo o **Usar reglas de idioma**. Con las reglas iniciales, el chino se traduce al inglés y los demás idiomas al chino. Puedes cambiar el destino general o añadir reglas para idiomas concretos.
- Fija una tarjeta para conservarla mientras traduces otro texto. Pulsa **×** para cerrarla o usa **Cerrar todas las traducciones** para cerrar todas.

Pulsa con fuerza una palabra para consultarla en macOS. Si solo aparece el diccionario, traduce la selección. PP divide los textos largos en secciones. Desactiva **Usar el contexto previo en textos largos** si las secciones son independientes.

## Dictado y solución de problemas

- En **Ajustes → Permisos**, concede acceso a Accesibilidad, al micrófono y al reconocimiento de voz. En **Dictado**, elige el **Idioma del dictado** que vas a hablar. Haz clic en un campo de texto, pulsa **F5** para empezar y vuelve a pulsarlo para insertar el resultado. Activa **Traducir dictado** para traducirlo antes de insertarlo.
- El panel permanece abierto al hacer clic fuera. Muestra las correcciones del dictado y, si activas la traducción, el texto traducido debajo. Pulsa **×**, **F5** o el atajo opcional **Insertar texto y terminar el dictado** para insertar el resultado final. Si cambiaste de campo, cópialo desde el menú de PP. Cancela el dictado para descartarlo.
- Si se activa el dictado de macOS, usa **Asignar F5 a la tecla del micrófono…** en **Dictado**. PP restaura la tecla al salir.
- Si PP no puede insertar el texto o cambiaste de campo, elige **Copiar texto sin insertar**. Si falla la traducción de la selección, revisa Accesibilidad en Ajustes del Sistema y vuelve a abrir el menú del gato. Puedes usar el portapapeles o Servicios como alternativa.

## Actualización y desinstalación

- Consulta **Acerca de PP** para ver la versión y el estado de las actualizaciones. En **Ajustes → Actualizaciones** puedes cambiar la frecuencia de comprobación y habilitar las descargas automáticas. PP comprueba a diario de forma predeterminada y pide permiso antes de instalar y reiniciar. Una actualización sustituye la app en la misma ubicación y elimina la copia anterior tras completar el reinicio. Hasta la versión 0.1.1 hay que descargar una actualización completa una vez. Las siguientes pueden ser más pequeñas si el modelo coincide.
- Activa **Abrir al iniciar sesión** en **Ajustes → General** para iniciar PP al entrar en tu Mac.
- Usa **Ajustes → General → Desinstalar PP → Enviar a la papelera y borrar los ajustes** para retirar la copia actual, borrar ajustes, quitar PP del inicio de sesión y restaurar la tecla.

## Actualizaciones del modelo y notas sobre palabras

Cuando haya una actualización del modelo de traducción, puedes descargarla en **Acerca de PP → Modelo**. PP busca actualizaciones del modelo con la misma frecuencia que las de la app y las descarga cuando se lo pides. Comprueba la firma de los datos de actualización y verifica el archivo descargado antes de usar el modelo en la siguiente traducción. Si la descarga o la verificación falla, PP vuelve al modelo anterior o al incluido. El modelo incluido funciona sin conexión. Al desinstalar PP desde Ajustes se borran también los modelos y diccionarios descargados.

PP busca cada palabra en el diccionario de su idioma de origen. Las entradas en inglés proceden de Open English Wordnet 2026. Las de otros idiomas provienen del Wikcionario en inglés, a través de Kaikki y Wiktextract. El modelo local traduce las acepciones que encuentra al idioma de destino que hayas elegido. La traducción puede ser imprecisa. Si hace falta, PP consulta otros diccionarios instalados y omite la nota si no encuentra coincidencias.

PP incluye diccionarios de chino, inglés, español, francés, portugués, ruso, japonés y coreano. Puedes descargar o quitar otros diccionarios desde **Ajustes**. Una vez instalados, funcionan sin conexión y sin depender del diccionario de macOS. La cobertura varía según el idioma y el sistema de escritura.

En las apps compatibles podrás seguir usando la consulta de macOS. Si solo aparece el diccionario del sistema, prueba **Traducir texto seleccionado**.

## Privacidad

PP solo lee el portapapeles al recibir el comando de traducirlo y no guarda un historial. El resultado de dictado que no pudo insertar se conserva temporalmente en memoria. Las actualizaciones se consultan y descargan de GitHub. La función de consulta de macOS puede conectarse a Apple.

---

[Notas de la versión](CHANGELOG.md) · [Desarrollo y verificación de PP](testing.md) · [Contribuir a PP](CONTRIBUTING.md) · [Informar de un problema de seguridad](SECURITY.md) · [Avisos de terceros](THIRD_PARTY.md) · [MIT](../../../LICENSE)
