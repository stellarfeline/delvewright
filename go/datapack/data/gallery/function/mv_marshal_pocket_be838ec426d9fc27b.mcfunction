execute if score #mrun_marshal_pocket_be838ec426d9fc27b dw.sys matches 1 run return fail
tag @e[tag=dw_npc_marshal,tag=dw_npc] remove dw_watch
scoreboard players set #mrun_marshal_pocket_be838ec426d9fc27b dw.sys 1
scoreboard players set #mt_marshal_pocket_be838ec426d9fc27b dw.sys 0
schedule function gallery:mv_tick_marshal_pocket_be838ec426d9fc27b 1t
