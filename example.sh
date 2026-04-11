#!/bin/sh

wsm="./rs-jptxt2tokens.wasm"

echo '
	hello, world
	OOOの最寄駅は押上駅です。
' |
	wasmtime run "${wsm}"
