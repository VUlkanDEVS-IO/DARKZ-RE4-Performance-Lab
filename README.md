# DARKZ RE4 Performance Lab

Ferramenta independente de telemetria para ArkOS/R36S. Não lê, descriptografa,
desmonta, modifica nem contorna o executável ou os dados proprietários do OldBits.

## Mede
- Uso total de CPU (amostragem de /proc/stat)
- RAM total/disponível
- Frequência atual da CPU e governor, quando expostos pelo kernel
- Temperaturas dos sensores em /sys/class/thermal
- PID e RSS aproximado do processo cujo nome corresponda ao filtro

Não mede FPS/GPU busy diretamente: isso exige suporte específico do driver ou
telemetria exposta pelo próprio jogo. Não altera frequências, governor ou sistema.

## Uso no R36S
`./darkz-re4-perf 300 re4 /roms/ports/DARKZ-RE4-Performance-Lab/re4-perf.csv`

Argumentos: duração em segundos (5–86400), filtro do nome do processo e caminho
do CSV. Execute durante uma sessão normal do jogo. Para comparar, faça uma
coleta em repouso e outra durante jogo.

## Build ARM64
O workflow usa `cross` para compilar o target AArch64 Linux musl em ambiente
cross-compilation. O artefato resultante é um executável independente.

## Limites
A leitura de RSS assume páginas de 4096 bytes, comum no RK3326. Os sensores
são leituras do kernel. A ferramenta não altera clocks nem perfis térmicos.
