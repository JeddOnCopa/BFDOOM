# BFEngine v0.5.0 — propuesta de simulación en tiempo real

## Contrato entre anfitrión y juego

El anfitrión mide tiempo monotónico, recibe eventos del sistema operativo, entrega bytes y presenta fotogramas. Brainfuck decide el orden de actualización, conserva el estado de teclas y botones, calcula el movimiento, resuelve colisiones, cambia de arma, aplica daño y decide qué fotograma emitir. Las dos VM de Python siguen siendo referencias semánticas. El protocolo interactivo y el juego por turnos de v0.4.1 permanecen disponibles mientras se valida el nuevo modo.

La propuesta reutiliza el [protocolo binario de v0.4](angular-engine.md#future-real-time-input-and-mouse-contract).

| Mensaje | Decisión propuesta |
| --- | --- |
| `0x80 n` | Procesar `n` pasos fijos. Rust calcula cuántos vencieron. Brainfuck ejecuta todos esos pasos en orden. |
| `0x81 máscara` | Sustituir el estado de movimiento mantenido. La VM conserva la máscara entre pasos. |
| `0x82 dx16le` | Acumular un delta horizontal con signo. La sensibilidad, el residuo fraccionario y la rotación son estado Brainfuck. |
| `0x83 máscara` | Actualizar los botones del ratón. Se acepta la misma entrada desde un generador de pruebas durante el desarrollo. |
| `0x84 máscara` | Encolar los flancos de disparo, recarga, interacción y selección. Los eventos conservan su orden. |
| `0x85` | Pedir una presentación del estado más reciente. La VM puede emitir un fotograma completo del último estado confirmado. |

El anfitrión encola paquetes completos antes de entregarlos. `Input::Pending` cede el control al bucle de eventos sin escribir en la cinta ni adelantar la instrucción de lectura. EOF termina la sesión en un límite de paquete. La integración debe probar paquetes fragmentados, eventos juntos y EOF a mitad de un paquete. Un búfer de salida separa el render de la terminal. El anfitrión puede descartar presentaciones pendientes o reemplazar un fotograma ya recibido por otro más reciente. La simulación conserva los pasos y los eventos de entrada en orden.

## Reloj y orden determinista

- **Simulación propuesta a 60 Hz.** Convertir tiempo monotónico a pasos usando un acumulador entero de nanosegundos escalados por 60 y un umbral de 1.000.000.000. Esto evita acumular el error de redondeo de 16,666… ms. El reloj anfitrión se usa para programar, mientras que el juego consume pasos enteros.
- **Presentación inicial a 30 Hz.** Pedir un fotograma tras cada dos pasos confirmados. Probar después 60 Hz con la misma secuencia de pasos y eventos. El modo de replay suministra los pasos explícitos del registro, con independencia de la velocidad del anfitrión.
- **Carga transitoria.** Ceder al sistema operativo después de cuatro pasos de recuperación. Conservar la deuda acumulada y omitir solicitudes de presentación mientras se recupera. Si el atraso continúa, medirlo y declararlo como sobrecarga. Prohibir recuperar tiempo con un salto de posición, de temporizador o de IA.
- **Orden por paso.** Incorporar flancos y estados mantenidos, actualizar orientación, mover y resolver colisiones, avanzar enfriamientos y recarga, resolver entradas de combate, actualizar enemigos por ranura, aplicar efectos y progresión, y confirmar el estado. Conservar reglas de desempate del DDA y de las colisiones.

## Estado Brainfuck

El desplazamiento se expresa en unidades por segundo y se integra con residuos de punto fijo por eje. Para tasas que no se representan con la posición Q4.4 actual, mantener una posición interna de mayor precisión y cuantizar al consultar el render. Normalizar la entrada diagonal y trasladar los residuos tras cada paso. Limitar el desplazamiento por eje o subdividirlo si puede saltar un obstáculo. La velocidad depende de los pasos de simulación y nunca de los fotogramas presentados.

El disparo y la recarga usan contadores enteros de pasos, con decremento saturado. El flanco de disparo prueba el arma, el enfriamiento y la munición. La recarga válida crea un evento pendiente y transfiere munición al completar el temporizador. Brainfuck decide qué eventos cancelan o bloquean una recarga. Los enemigos conservan sus relojes de movimiento y ataque por ranura. Las decisiones, el presupuesto de pasos hasta el siguiente turno de IA y la cadencia se expresan en pasos fijos.

El adaptador de ratón entregará deltas, nunca ángulos de cámara calculados. Debe ser posible sustituirlo por un replay y reproducir orientación y combate byte por byte. Renderizar no debe consumir munición, adelantar relojes ni cambiar enemigos. En v0.4.1 la mira y la visibilidad de exploración pueden depender del render. Para v0.5.0, el paso de simulación calcula la puntería y aplica la política de descubrimiento con una frecuencia fija, o en el momento de cada acción que lo requiere. La petición de presentación solo lee el estado confirmado.

## Orden de implementación y prueba

1. Definir un artefacto de diagnóstico Brainfuck con eventos versionados y un receptor por paquetes. Comparar salida, cinta y puntero con las referencias Python y la CLI Rust en los runners autorizados.
2. Implementar pasos fijos, entrada mantenida y deltas horizontales inyectados desde el arnés. Ejecutar un replay a 15, 30 y 60 FPS de presentación y con ráfagas de demora. La posición, el rumbo y el estado de simulación por paso deben coincidir.
3. Implementar los temporizadores de armas y las cadencias de enemigos. Verificar flancos simultáneos, mantener y soltar botones, cancelación de recarga, colisiones, pausas y sobrecarga.
4. Medir entrada, dos pasos de simulación, render, transferencia y repintado de terminal por separado y juntos. Exigir 30 FPS con la resolución actual antes de considerar 60 FPS o cambiar la rejilla. Probar terminales reales en Windows y Linux. Evaluar ratón físico después de que los replays produzcan el mismo estado.

La [validación de v0.4.1](bfvm-native-validation.md) fija el coste medido de referencia y la diferencia entre el arnés de biblioteca y una validación de CLI.
