execute if score #mrun_curator_pedestal dw.sys matches 1 run return fail
tag @e[tag=dw_npc_curator,tag=dw_npc] remove dw_watch
scoreboard players reset @e[tag=dw_npc_curator,tag=dw_npc] dw.hop
scoreboard players set #mrun_curator_pedestal dw.sys 1
scoreboard players set #mt_curator_pedestal dw.sys 0
schedule function gallery:mv_tick_curator_pedestal 1t
