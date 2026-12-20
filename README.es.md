# Multiple Spirit Ashes

**[Descargar 1.0.7](https://github.com/ArialSenki/MultipleSpiritAshes/releases/download/v1.0.7/MultipleSpiritAshes-1.0.7-ER-1.17-1.17.1-1.17.2.zip)** · [Compatibilidad](https://github.com/ArialSenki/MultipleSpiritAshes/releases/download/v1.0.7/MultipleSpiritAshes-1.0.7-Compatibility-ER-1.17-1.17.1-1.17.2.zip) · [Nexus Mods](https://www.nexusmods.com/eldenring/mods/11158?tab=files) · [Historial](HISTORY.md) · [English](README.md)

Invoca varios espíritus en Elden Ring y despídelos por separado. Por ejemplo, invoca a los lobos y después a la medusa. Con los ajustes predeterminados, si vuelves a usar las cenizas de la medusa, solo se irá ella.

**Juega sin conexión y con Easy Anti-Cheat desactivado.** Para PC con Elden Ring 1.17, 1.17.1 o 1.17.2. En la 1.17 y en la 1.17.1 japonesa se revisaron archivos sin ejecutar el juego. La invocación múltiple en cooperativo queda pendiente de prueba.

## Qué archivo elegir

- **Si ya tienes NativeTweaks r135 o posterior**, abre los ajustes de cenizas en su menú. Si cargas la DLL independiente, la copia integrada queda desactivada.
- **Estándar** muestra una fila con el nombre y la vida de cada espíritu.
- **Compatibilidad** conserva el panel original, útil si otro mod lo modifica. La DLL es idéntica en los dos ZIP de 1.0.7. La opción que cambia es `HudRows=false` en el INI.

## Instalación y configuración

1. Guarda una copia de tu partida y tu configuración. Instala un solo ZIP con MO2 Revamped, elige **Use standard MO2 layout**, activa el mod e inicia el juego desde MO2.
2. Mantén `MultipleSpiritAshes.dll` y `MultipleSpiritAshes.ini` juntos. Si utilizas otro cargador, revisa los [pasos de instalación](standalone/README.md#installation). El complemento de Elden Ring para el MO2 original solo se confirmó con 1.17.1.
3. Para limitar las invocaciones, ajusta `MaxActiveAshes`. Con `RepeatSameAsh=true`, repetir las mismas cenizas invoca otra copia en lugar de despedir al espíritu. Cada invocación tiene su coste de PC.
4. Para quitarlo, cierra el juego y desactiva el mod en tu gestor o retira la DLL y el INI. Conserva tus copias de seguridad.

En MO2, si has activado el registro, puedes encontrarlo en `overwrite\DLLs\MultipleSpiritAshes.log`. Para [informar de un problema](https://github.com/ArialSenki/MultipleSpiritAshes/issues), incluye la versión del juego, el cargador, el ZIP que elegiste y qué cenizas usaste. Borra los datos personales del fragmento de registro que compartas.

[Controles y créditos](standalone/README.md) · [Compilación](README.md#building) · [Código de terceros](README.md#third-party-code) · [Licencias](README.md#license)
