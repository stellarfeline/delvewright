execute if score #mrun_warden_pocket dw.sys matches 1 run return fail
tag @e[tag=dw_npc_warden,tag=dw_npc] remove dw_watch
scoreboard players reset @e[tag=dw_npc_warden,tag=dw_npc] dw.hop
scoreboard players set #mrun_warden_pocket dw.sys 1
scoreboard players set #mt_warden_pocket dw.sys 0
schedule function gallery:mv_tick_warden_pocket 1t
