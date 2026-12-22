#!/bin/sh
# ACEITE DE LAN VIRTUALIZADA (spec 127) - duas pilhas de rede em namespaces
# separados, ligadas por um par veth (segmento Ethernet virtual). O cliente
# conecta ao IP 10.213.0.1, que NAO e loopback: o trafego atravessa o veth.
#
# Uso: scripts/aceite/lan_virtual.sh [ticks]
# Requisitos: user+net namespaces sem privilegio (unshare -rn), iproute2, ping.
# Nao substitui a LAN fisica (duas maquinas): prova o caminho de rede entre
# pilhas isoladas, sem loopback.
set -eu

TICKS=${1:-300}
ALVO_DIR=$(pwd)
SERVIDOR="$ALVO_DIR/target/debug/examples/servidor_rede"
CLIENTE="$ALVO_DIR/target/debug/examples/cliente_rede"

for binario in "$SERVIDOR" "$CLIENTE"; do
    if [ ! -x "$binario" ]; then
        echo "falta o binario $binario (rode cargo build -p insurgencia-servidor --example servidor_rede --example cliente_rede)" >&2
        exit 2
    fi
done
if ! command -v unshare >/dev/null 2>&1 || ! unshare -rn -- true 2>/dev/null; then
    echo "user+net namespaces indisponiveis (unshare -rn); veja o cenario 3b do roteiro" >&2
    exit 2
fi

LADO_B=$(mktemp)
trap 'rm -f "$LADO_B"' EXIT
cat > "$LADO_B" <<'LADO_B_FIM'
set -eu
ip link set lo up
while ! ip link show veth1 >/dev/null 2>&1; do sleep 0.1; done
ip addr add 10.213.0.2/24 dev veth1
ip link set veth1 up
echo "--- rota do lado B:"
ip route get 10.213.0.1
echo "--- ping B -> A:"
if ping -c 2 -W 1 10.213.0.1 >/dev/null; then
    echo "ok (2 pacotes pelo veth)"
else
    echo "FALHOU (o caminho veth nao passou)"
fi
sleep 1
exec "$ALVO_DIR/target/debug/examples/cliente_rede" 10.213.0.1:7777 "$TICKS"
LADO_B_FIM

unshare -rn -- env ALVO_DIR="$ALVO_DIR" TICKS="$TICKS" LADO_B="$LADO_B" sh -c '
set -eu
ip link add veth0 type veth peer name veth1
ip addr add 10.213.0.1/24 dev veth0
ip link set veth0 up
unshare -n -- sh "$LADO_B" &
B=$!
trap "kill $B 2>/dev/null || true" EXIT
sleep 0.5
ip link set veth1 netns $B
"$ALVO_DIR/target/debug/examples/servidor_rede" "$TICKS" 1 10.213.0.1:7777
wait $B
'