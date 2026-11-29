#!/bin/bash
# Measures the repro in a running game with only this mod: a 20 s capture with none of the blocks, then with 100 of
# each kind (10 x 10 at y 101, in view), then vanilla controls (100 furnaces, 100 chests).
#   CTL="sunrise-ctl --socket <control socket>" REPORTS=<game home>/reports bash measure.sh
q() { $CTL command "$1" > /dev/null; }
$CTL wait-ready > /dev/null
for x in "gamerule advance_time false" "time set day" "difficulty peaceful" "gamerule do_mob_spawning false" "weather clear" \
         "gamemode spectator" "fill -2 99 -2 12 99 12 minecraft:stone" "fill -2 100 -2 12 106 12 minecraft:air" "tp @s 5 108 -6 0 35"; do q "$x"; done
cap() {  # cap NAME: settle 5 s, a 20 s profile of both sides, saved as NAME.hzperf
  $CTL wait 100 > /dev/null
  local s; s=$($CTL profile start --seconds 20); $CTL wait 420 > /dev/null
  for i in $(seq 20); do $CTL profile status | grep -q '"capturing":false' && break; sleep 2; done
  cp "$REPORTS/$(echo "$s" | grep -o 'profile-[0-9Z-]*\.hzperf')" "$1.hzperf"
  python mspt.py --spans "$1.hzperf" | grep -E "tick_block_entities |eg_block_entities |^side"
}
cap none
for kind in becostrepro:tick_only becostrepro:render_only becostrepro:both minecraft:furnace minecraft:chest; do
  q "fill 0 101 0 9 101 9 $kind"
  cap "${kind#*:}"
  q "fill 0 101 0 9 101 9 minecraft:air"
done
