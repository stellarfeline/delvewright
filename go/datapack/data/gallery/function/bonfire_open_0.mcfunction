advancement revoke @s only gallery:bf_0
execute unless score #bf_0 dw.sys matches 1 run return fail
scoreboard players set @s dw.rest_at 0
scoreboard players reset @s dw.rest
scoreboard players enable @s dw.rest
dialog show @s gallery:bonfire_0
