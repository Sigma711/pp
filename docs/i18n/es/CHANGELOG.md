# Notas de la versión

[PP](README.md) · [English](../../../CHANGELOG.md)

## 0.1.4

### ✨ Novedades

- **Consulta palabras sin conexión.** PP incluye ocho diccionarios. Añade o quita otros en **Ajustes → Diccionarios**. PP traduce en tu Mac las acepciones que encuentra al idioma que elijas.
- **Sigue el dictado mientras hablas.** Un panel flotante muestra el texto reconocido y, en modo de traducción, una vista previa de la traducción. Configura el atajo opcional **Insertar texto y terminar el dictado** en Ajustes.
- **Actualiza el modelo de traducción por separado.** Cuando haya una actualización del modelo, abre **Acerca de PP → Modelo** para descargarla. PP comprueba la firma de los datos de actualización y verifica el archivo descargado. Después usa el modelo en la siguiente traducción.

### 🛠 Mejoras

- «Acerca de PP» muestra el tamaño de la descarga junto a la versión disponible de la app.
- Si desinstalas PP desde Ajustes, también se eliminan los modelos y diccionarios descargados.

### 🩹 Correcciones

- Al terminar un dictado traducido, PP usa el texto definitivo aunque la vista previa todavía esté actualizándose.

## 0.1.3

### ✨ Novedades

- Antes de descargar una actualización, PP comprueba que puede localizar la aplicación instalada y escribir en su carpeta.

### 🛠 Mejoras

- Si falla una actualización, PP te indica si no pudo encontrar la aplicación, preparar la instalación, verificar la actualización o reemplazar la aplicación, y te dice qué puedes hacer.
- PP ahora se distribuye con un certificado autofirmado fijo. Al actualizar una copia con esta firma, PP comprueba que la actualización use el mismo certificado.

### 🩹 Correcciones

- Cuando macOS ejecuta PP desde una ubicación temporal, PP comprueba el modelo de traducción de la aplicación instalada. Si coincide con el de la nueva versión, puede usar la actualización más pequeña.

Si actualizas desde una versión con firma ad hoc, macOS puede pedirte que concedas los permisos de nuevo.

## 0.1.2

### ✨ Novedades

- En **Ajustes → General** puedes asignar atajos globales distintos a la traducción del texto seleccionado y del portapapeles. Los dos son opcionales.
- PP puede descargar una actualización más pequeña si tu Mac ya tiene el modelo de traducción de la nueva versión. Las versiones hasta la 0.1.1 siguen descargando el ZIP completo.

### 🛠 Mejoras

- Los ajustes se organizan en General, Traducción, Dictado, Permisos y Actualizaciones. En Traducción puedes fijar el idioma de destino o aplicar reglas de idioma.
- La documentación y las notas de la versión están disponibles en los 13 idiomas de la interfaz.
- Las versiones de distribución se pueden firmar con la misma identidad de Developer ID para facilitar que macOS reconozca las actualizaciones posteriores. Al pasar de una versión con firma ad hoc, es posible que tengas que conceder permisos de nuevo.
- Las acciones habituales están a mano en el menú del gato. Abre Ajustes para cambiar tus preferencias.

### 🩹 Correcciones

- La actualización desde la app sustituye PP en su ubicación de instalación y elimina la versión anterior cuando se completa el cambio.
- F5 reconoce los editores de varias líneas que permiten reemplazar texto mediante el contenido del campo y la selección. Si el editor no admite la inserción directa, elige **Copiar texto sin insertar** en el menú del gato.
- F5 consulta la aplicación activa si macOS no indica qué campo tiene el foco. Se corrigió la inserción del dictado en áreas de texto simples de WebKit.

## 0.1.1

### ✨ Novedades

- **Traducir una selección.** Selecciona texto y usa el menú del gato, el atajo que elijas o **Servicios → Traducir con PP** en una app compatible. Se conserva el contenido del portapapeles.
- **Ver varias traducciones a la vez.** Fija tarjetas una al lado de otra, arrástralas para colocarlas y ciérralas juntas desde el menú del gato.
- **Elegir pares de idiomas.** El modo automático traduce del chino al inglés y de los demás idiomas al chino. Puedes cambiar la regla predeterminada y añadir excepciones en Ajustes.
- **Elegir apariencia.** Usa la del Mac o aplica el modo claro u oscuro a todas las ventanas de PP desde Ajustes.
- **13 idiomas de interfaz.** Se añaden portugués, alemán, ruso, árabe, persa, indonesio, japonés y coreano. El árabe y el persa se muestran de derecha a izquierda.
- **Gestionar actualizaciones.** En «Acerca de PP» puedes ver la versión instalada, sus notas y el progreso de la actualización. En Ajustes puedes cambiar la hora de la comprobación diaria o desactivarla. La instalación requiere confirmación, aunque hayas activado la descarga automática.

### 🛠 Mejoras

- El gato de la barra de menús muestra bigotes en modo dictado y sonríe mientras graba.
- Los comandos de traducción están a mano en el menú. Los ajustes reúnen las reglas de idioma, el atajo de selección, el inicio de sesión y las actualizaciones.
- Los textos largos se muestran encima de la traducción. Amplía la vista previa de dos líneas para leer el original completo.

### 🩹 Correcciones

- Al abrir PP varias veces se comparte una sola instancia principal.
- Las definiciones del diccionario conservan su tamaño mientras llega la traducción local.
- La consulta vuelve a conectarse si una app recién abierta rechaza inicialmente las notificaciones y espera a los diccionarios que tardan en cargar. Ya no traduce una selección completa como si fuera una sola palabra.
- Iniciar otra consulta o un dictado mantiene los resultados fijados.

## 0.1.0

**Primera versión pública** · Chip de Apple · macOS 27 o posterior · No requiere cuenta

[**Descargar PP para Mac ↓**](https://github.com/Sigma711/pp/releases/download/v0.1.0/PP-0.1.0-macOS-arm64.dmg) · [Guía de instalación](https://github.com/Sigma711/pp#install-in-three-steps)

Abre el DMG, arrastra **PP** a **Aplicaciones** y ábrelo desde esa carpeta. Verás un gato en la barra de menús. La app incluye el modelo de traducción. Esta versión tiene firma ad hoc y Apple aún no la ha notarizado.

### ✨ Novedades

- **Traducir cuando lo necesites.** Usa la opción Consultar o traduce un pasaje que hayas copiado. Hay 102 opciones de idioma y sistema de escritura.
- **Fijar un resultado.** Mantén la traducción visible al cambiar de app. Coloca el puntero sobre los pasajes largos para mostrar una barra de desplazamiento que puedes arrastrar.
- **Dictar con F5.** Pulsa una vez para empezar y otra para insertar el texto. Puedes traducirlo antes de insertarlo.
- **Elegir el idioma de la interfaz.** Disponible en inglés, chino simplificado, chino tradicional, español y francés.
- **Actualizar desde el menú del gato.** Busca una versión nueva, lee sus notas y elige cuándo descargarla y reiniciar.

### 🛠 Mejoras

- **Definiciones más legibles.** Cada acepción numerada empieza en una línea distinta. Las pronunciaciones se agrupan con sus traducciones.
- **Traducir textos largos.** Cada sección puede usar un breve fragmento de las traducciones anteriores como contexto. Desactiva la opción si prefieres traducir cada sección por separado.
- **Configuración más sencilla.** Abre los ajustes de Accesibilidad desde el menú. Si concedes el permiso en dos minutos, PP se vuelve a conectar.
- **Menos memoria en reposo.** El proceso de traducción se cierra después de cada sección.

### 🩹 Correcciones

Se corrigieron estos problemas durante el desarrollo de la primera versión pública.

- Cerrar un resultado cancela las tareas pendientes y evita que una traducción anterior vuelva a abrir la tarjeta.
- Si cambia la selección, PP detiene la inserción. Puedes recuperar el texto desde el menú.
- Se liberan los bloqueos de la asignación del teclado aunque otro proceso conserve temporalmente un descriptor de archivo duplicado.
- Al compilar sobre una app anterior, ya no quedan archivos antiguos que invaliden la firma.
