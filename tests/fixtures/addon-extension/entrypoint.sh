#!/bin/sh
while IFS= read -r line; do
  id=$(printf '%s\n' "$line" | sed 's/.*"id":\([0-9]*\).*/\1/')
  case "$line" in
    *'"method":"execute"'*) printf '{"id":%s,"result":"ext-ok"}\n' "$id" ;;
    *) printf '{"id":%s,"result":null}\n' "$id" ;;
  esac
done
