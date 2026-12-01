#> The Gallery: NPC `npc/curator`'s right-click reward runs and re-arms the interaction
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_tlk_curator
scoreboard players reset @a[tag=dw_t_tlk_curator,limit=1] dw.cast
# Grant the interaction advancement, exactly as a right-click
# does: the record is written.
execute as @a[tag=dw_t_tlk_curator,limit=1] run advancement grant @s only gallery:curator_interact
execute as @a[tag=dw_t_tlk_curator,limit=1] run function gallery:talk_curator
execute as @a[tag=dw_t_tlk_curator,limit=1] if entity @s[advancements={gallery:curator_interact=false}] run scoreboard players set #tlk_curator dw.sys 1
assert score #tlk_curator dw.sys matches 1
execute as @a[tag=dw_t_tlk_curator,limit=1] store success score #cst_curator dw.sys if score @s dw.cast matches -2147483648..
assert score #cst_curator dw.sys matches 1
