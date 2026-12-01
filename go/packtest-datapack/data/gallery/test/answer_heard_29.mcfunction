#> The Gallery: answer `trigger/dw-answer-trig-strike-the-sentinel-not-yet` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_29
dummy dwah29 spawn
execute at @a[tag=dw_t_ah_29,limit=1] run tp @a[name=dwah29,limit=1] ~1 ~ ~
scoreboard players set #heard_dw_answer_trig_strike_the_sentinel_not_yet dw.sys 0
execute as @a[tag=dw_t_ah_29,limit=1] run function gallery:trig_dw_answer_trig_strike_the_sentinel_not_yet
assert score #heard_dw_answer_trig_strike_the_sentinel_not_yet dw.sys matches 2..
dummy dwah29 leave
