#!/bin/sh
while IFS= read -r line; do
  id=$(printf '%s\n' "$line" | sed 's/.*"id":\([0-9]*\).*/\1/')
  printf '{"id":%s,"result":{"cells":[{"x":0,"y":0,"symbol":"*","fg":{"rgb":[255,0,0]},"bg":null,"modifiers":["Bold"]}]}}\n' "$id"
done
