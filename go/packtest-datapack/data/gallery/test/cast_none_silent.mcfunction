#> The Gallery: every `"none"` scene consumes the interaction and opens nothing
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_castnone
# -- npc `npc/warden` scene 1 (`"none"`, declared by `quest/near-hall`) --
scoreboard players set #party dw.qa_near_hall 1
# Grant the interaction advancement, exactly as a right-click
# does: the record is written.
execute as @a[tag=dw_t_castnone,limit=1] run advancement grant @s only gallery:warden_interact
# Run the reward the advancement fires. It must revoke (consume)
# the record and, for a silent scene, do nothing else.
execute as @a[tag=dw_t_castnone,limit=1] run function gallery:talk_warden
assert score @a[tag=dw_t_castnone,limit=1] dw.cast matches 1
# The record is consumed, so the advancement is re-armed: a
# second right-click still works (no dead NPC).
scoreboard players set #cnone_warden_1 dw.sys 0
execute as @a[tag=dw_t_castnone,limit=1] if entity @s[advancements={gallery:warden_interact=false}] run scoreboard players set #cnone_warden_1 dw.sys 1
assert score #cnone_warden_1 dw.sys matches 1
