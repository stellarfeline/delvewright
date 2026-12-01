scoreboard players set #party dw.campaign 1
advancement grant @a only gallery:campaign_complete
tellraw @a [{"color":"gold","fallback":"%s — complete.","translate":"delve.gallery.delvewright.ui.campaign.complete","with":[{"fallback":"The Gallery","translate":"delve.gallery.world.title"}]},{"text":"\n"},{"color":"gray","fallback":"A Delvewright delve.","translate":"delve.gallery.delvewright.ui.campaign.signature"}]
title @a title {"bold":true,"color":"gold","fallback":"Delve Complete","translate":"delve.gallery.delvewright.ui.campaign.banner"}
title @a subtitle {"color":"yellow","fallback":"The Gallery","translate":"delve.gallery.world.title"}
execute as @a at @s run playsound minecraft:ui.toast.challenge_complete player @s
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery campaign]"}
