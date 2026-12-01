#> The Gallery: answer `trigger/dw-answer-trig-ask-the-page-done` is heard by every player near what was pressed, not by the presser alone
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ah_30
dummy dwah30 spawn
execute at @a[tag=dw_t_ah_30,limit=1] run tp @a[name=dwah30,limit=1] ~1 ~ ~
scoreboard players set #heard_dw_answer_trig_ask_the_page_done dw.sys 0
execute as @a[tag=dw_t_ah_30,limit=1] run function gallery:trig_dw_answer_trig_ask_the_page_done
assert score #heard_dw_answer_trig_ask_the_page_done dw.sys matches 2..
dummy dwah30 leave
