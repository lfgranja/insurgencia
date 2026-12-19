#!/usr/bin/env bash
# Prova "duas máquinas" para a fatia de rede (spec 100) sem VM:
# dois network namespaces independentes ligados por um veth; o servidor roda
# num e dois clientes no outro.
#
# Requisitos: Linux com user namespaces (unshare -Urn), ip, nsenter.
# Venue: máquina local; nada escuta fora dos namespaces.
set -euo pipefail

RAIZ=$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)
TICKS=${TICKS:-60}
ALVO=${CARGO_TARGET_DIR:-$RAIZ/target}
SERVIDOR="$ALVO/debug/examples/servidor_rede"
CLIENTE="$ALVO/debug/examples/cliente_rede"

if ! command -v unshare >/dev/null || ! command -v nsenter >/dev/null; then
    echo "lan: unshare/nsenter ausentes: prova N/A nesta máquina" >&2
    exit 0
fi
if [ ! -x "$SERVIDOR" ] || [ ! -x "$CLIENTE" ]; then
    echo "lan: exemplos não compilados; rode cargo build -p insurgencia-servidor --examples" >&2
    exit 1
fi

SAIDA=$(mktemp -d)
trap 'rm -rf "$SAIDA"' EXIT

unshare -Urn bash -c '
set -euo pipefail
SERVIDOR=$1; CLIENTE=$2; TICKS=$3; SAIDA=$4
unshare -n sleep 300 & p1=$!
unshare -n sleep 300 & p2=$!
trap "kill $p1 $p2 2>/dev/null || true" EXIT
sleep 0.3
ip link add va type veth peer name vb
ip link set va netns "$p1"
ip link set vb netns "$p2"
nsenter -t "$p1" -n -- ip link set lo up
nsenter -t "$p1" -n -- ip addr add 10.200.0.1/24 dev va
nsenter -t "$p1" -n -- ip link set va up
nsenter -t "$p2" -n -- ip link set lo up
nsenter -t "$p2" -n -- ip addr add 10.200.0.2/24 dev vb
nsenter -t "$p2" -n -- ip link set vb up
nsenter -t "$p1" -n -- "$SERVIDOR" "$TICKS" 2 10.200.0.1:0 > "$SAIDA/servidor.log" 2>&1 & ps=$!
endereco=""
for _ in $(seq 1 100); do
    endereco=$(sed -n "s/^SERVIDOR //p" "$SAIDA/servidor.log" | head -1)
    [ -n "$endereco" ] && break
    sleep 0.1
done
if [ -z "$endereco" ]; then
    echo "lan: servidor nao publicou endereco" >&2
    cat "$SAIDA/servidor.log" >&2
    exit 1
fi
echo "lan: servidor em $endereco (namespace A)"
nsenter -t "$p2" -n -- "$CLIENTE" "$endereco" "$TICKS" > "$SAIDA/cliente1.log" 2>&1 & c1=$!
nsenter -t "$p2" -n -- "$CLIENTE" "$endereco" "$TICKS" > "$SAIDA/cliente2.log" 2>&1 & c2=$!
wait "$ps" "$c1" "$c2"
cat "$SAIDA/servidor.log" "$SAIDA/cliente1.log" "$SAIDA/cliente2.log"
grep -q "convergiu=true" "$SAIDA/cliente1.log"
grep -q "convergiu=true" "$SAIDA/cliente2.log"
grep -q "^FIM" "$SAIDA/servidor.log"
echo "lan ok: dois namespaces independentes convergiram via veth"
' _ "$SERVIDOR" "$CLIENTE" "$TICKS" "$SAIDA"
