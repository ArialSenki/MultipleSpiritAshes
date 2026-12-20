# Multiple Spirit Ashes 0.1.56 — Alfa 3

Versión temprana de prueba para Elden Ring (Windows, World Wide): **1.17.2 (eldenring.exe 2.7.2.0)** y **1.17.1 (2.7.1.0)**.

La Alfa 3 es la Alfa 1 con compatibilidad para Elden Ring 1.17.2 y sin archivo de HUD de reemplazo: los pocos cambios del HUD que necesita el mod se aplican ahora en memoria cuando el juego carga su HUD. Por lo demás, las funciones y los ajustes no cambian. La DLL detecta el ejecutable y solo modifica código cuyos bytes coinciden con las firmas verificadas para esa versión.

## Estado de la prueba

Esta compilación todavía no se ha validado dentro del juego. La alfa busca recoger comentarios sobre tres comportamientos:

- Invocar una ceniza distinta mientras otra sigue activa.
- Retirar una ceniza seleccionada sin retirar las demás.
- Mostrar una fila compacta con nombre y salud por cada invocación activa.

Los tres comportamientos siguen sin verificar. Esta prueba está dirigida a Elden Ring WW 2.7.2.0 y 2.7.1.0.

## Instalación

1. Haz una copia de tu partida/perfil y juega sin conexión, con Easy Anti-Cheat desactivado.
2. El archivo trae `mod/external_dlls/MultipleSpiritAshes.dll` y `mod/external_dlls/MultipleSpiritAshes.ini`. Deja los dos juntos (la DLL lee el INI y escribe `MultipleSpiritAshes.log` a su lado) y carga una sola copia de la DLL.
3. Mantén los ajustes del INI incluido durante la primera prueba.

El autor usa Mod Organizer 2 (esta alfa aún no se ha validado en el juego, ver Estado de la prueba). Mod Engine 3, Mod Engine 2 y Elden Mod Loader **no los ha probado** el autor: los pasos siguen la configuración propia de cada cargador. Se agradecen los informes. Cada cargador también tiene que ser compatible con tu versión del juego.

### Mod Organizer 2 (configuración del autor)

- Con el plugin Elden Ring MO2 Support (y su Archive Layout Installer), instala el archivo con MO2 y elige "Use standard MO2 layout" cuando lo pregunte. Activa el mod y arranca el juego desde MO2.
- El registro se escribe en `overwrite\DLLs\MultipleSpiritAshes.log` de MO2.

### Mod Engine 3 (sin probar)

- Descomprime el archivo junto a tu perfil `.me3`, por ejemplo en una carpeta `MultipleSpiritAshes`, de modo que quede `MultipleSpiritAshes/mod/external_dlls/MultipleSpiritAshes.dll` con su INI.
- Añádelo al perfil (las rutas son relativas al archivo `.me3`), conservando tus otras entradas:

  ```toml
  [[natives]]
  path = "MultipleSpiritAshes/mod/external_dlls/MultipleSpiritAshes.dll"
  ```
- Arranca el juego con ese perfil.

### Mod Engine 2 (sin probar)

- Copia `MultipleSpiritAshes.dll` y `MultipleSpiritAshes.ini` en `<Mod Engine 2>\mod\DLLs\`.
- En `config_eldenring.toml`, sección `[modengine]`, añade la DLL a `external_dlls`, conservando las DLL que ya cargas:

  ```toml
  external_dlls = [
    "mod\\DLLs\\MultipleSpiritAshes.dll"
  ]
  ```
- Arranca el juego con el lanzador de Mod Engine 2.

### Elden Mod Loader (sin probar)

- Pon Elden Mod Loader en `ELDEN RING\Game`, junto a `eldenring.exe` (`dinput8.dll` y `mod_loader_config.ini`), y crea `Game\mods`.
- Copia `MultipleSpiritAshes.dll` y `MultipleSpiritAshes.ini` en `Game\mods\`.
- El cambio del HUD se aplica cuando el juego carga su HUD por primera vez, así que la DLL tiene que cargarse pronto: pon `load_delay` de `Game\mod_loader_config.ini` en un valor bajo (por ejemplo `0`). Con un retraso largo el mod sigue funcionando, pero el HUD conserva su disposición original.
- Desactiva Easy Anti-Cheat (por ejemplo `Game\steam_appid.txt` con solo `1245620` y arranca `eldenring.exe`).

### Archivo del HUD

El paquete ya no incluye `menu/01_000_fe.gfx`. Cuando el juego abre su película del HUD, la DLL oculta el panel original de una sola ceniza y convierte seis filas del HUD que no se usan en las filas de cenizas, sobre el `01_000_fe.gfx` que se cargue; así puede usarse junto con mods que traen su propio archivo del HUD. Si a ese archivo le falta un elemento que necesita un cambio, ese cambio se omite y el HUD queda como se cargó. Pon `PatchHudMovie=false` en el INI para desactivarlo. Si instalaste una versión anterior, borra su `menu/01_000_fe.gfx`.

## Prueba e informe

Invoca una ceniza y luego prueba con otra distinta. Anota si aparece el segundo aviso de invocación y si la primera ceniza continúa activa. Si pruebas la retirada individual, vuelve a usar el objeto de la ceniza activa y comprueba si solo se retira esa. Revisa si el HUD muestra los nombres y valores de salud esperados.

Después de la sesión, incluye `external_dlls/MultipleSpiritAshes.log` en el informe (sus primeras líneas dicen si se parcheó el HUD). Indica también la versión del juego, los pasos que seguiste y cualquier otro mod que reemplace `menu/01_000_fe.gfx`.

Para volver atrás, desactiva este mod y restaura la copia de seguridad.
