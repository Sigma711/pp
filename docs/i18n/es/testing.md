# Desarrollo y verificación de PP

[PP](README.md) · [English](../../testing.md)

## Compilación

Usa un Mac con chip de Apple y macOS 27 o posterior. Instala el SDK de macOS 27 con Swift, Rust estable para `aarch64-apple-darwin`, Clippy, rustfmt y Python 3.9 o posterior. En la primera compilación se descargan unos 1,35 GB del modelo de traducción y el entorno arm64. Se comprueban las sumas SHA-256. Coloca la app en una ubicación fija antes de conceder permisos.

```sh
git clone https://github.com/Sigma711/pp.git
cd pp
make build
open dist/PP.app
```

## Pruebas automatizadas

`make test` comprueba Rust, Swift, los permisos, los atajos, los recursos de idioma y el diseño de AppKit fuera de pantalla. `make smoke` también compila la app, revisa todos los idiomas de menú y traduce tres ejemplos breves. `make verify` añade un documento de cinco secciones con el contexto activado y desactivado. Usa `make format` para aplicar el formato del código.

## Empaquetado y publicación

Después de `make verify`, ejecuta `./package.sh` y comprueba `shasum -a 256 -c SHA256SUMS` desde `dist/release/`. El empaquetado verifica la firma y prueba las actualizaciones con el ZIP completo y el ZIP diferencial, que reutiliza el modelo instalado. Actualiza `CHANGELOG.md` y previsualiza las notas con `./scripts/release-notes.sh v0.1.4`, usando la etiqueta prevista. Ejecuta manualmente el flujo de publicación en `main`. Indica la etiqueta y el resultado de `git rev-parse HEAD` como `verified_commit` tras verificar ese commit en un Mac con chip de Apple. El flujo publica los mismos archivos en GHCR y GitHub Releases.

## Publicación con un certificado autofirmado

El flujo de publicación exige configurar un método de firma completo. Para usar un certificado autofirmado, guarda su huella SHA-1 de 40 caracteres en la variable pública de Actions `PP_SELF_SIGNED_SHA1`. Guarda la identidad PKCS#12 protegida por contraseña y codificada en Base64 y su contraseña en los secretos de Actions `PP_SELF_SIGNED_P12_BASE64` y `PP_SELF_SIGNED_P12_PASSWORD`, respectivamente. Deja vacía la configuración de Developer ID. La publicación se detiene si faltan valores o no coincide la huella.

Para una compilación local, puedes definir `PP_SELF_SIGNED_SHA1` y usar la identidad correspondiente del llavero de inicio de sesión. Conserva el mismo certificado y el identificador `local.lilt.mac`. Comprueba que las actualizaciones acepten el mismo certificado y rechacen uno distinto. Apple no confía en el certificado ni ha notarizado la aplicación. Al actualizar desde una firma ad hoc, comprueba si macOS vuelve a pedir permisos.

## Firma con Developer ID

Configura la variable de Actions `PP_APPLE_TEAM_ID` y los secretos `PP_DEVELOPER_ID_P12_BASE64` y `PP_DEVELOPER_ID_P12_PASSWORD`. El flujo importa la identidad Developer ID Application en un llavero temporal de un ejecutor alojado por GitHub. Conserva el identificador del equipo al renovar el certificado. Si faltan credenciales, se detiene la publicación. Las compilaciones locales usan firma ad hoc de forma predeterminada. Para usar una identidad existente, configura `PP_CODESIGN_IDENTITY` y `PP_APPLE_TEAM_ID`. La primera migración desde una firma ad hoc puede requerir volver a conceder permisos.

## Verificación manual

Usa una cuenta de prueba de macOS para comprobar permisos, F5, el inicio de sesión y las actualizaciones. Dicta sobre una selección en un editor de varias líneas y comprueba el texto contiguo y el portapapeles. Si mueves el cursor durante el dictado o el editor carece de inserción directa, copia el resultado desde el menú de PP. El micrófono debe permanecer inactivo en un campo de contraseña. Comprueba también la consulta del sistema en TextEdit y Safari, el tema claro y oscuro y la descarga del ZIP completo si el modelo local no coincide.
