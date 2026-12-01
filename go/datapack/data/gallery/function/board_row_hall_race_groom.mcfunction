execute if score dw.r.groom dw.bd.hall_race matches -2147483648.. run return 0
scoreboard players display name dw.r.groom dw.bd.hall_race {"fallback":"The Groom","translate":"delve.gallery.npc.groom.name"}
scoreboard players add #bp_hall_race dw.sys 1
execute if score #bp_hall_race dw.sys matches 6.. run return 0
scoreboard players set dw.r.groom dw.bd.hall_race 6
scoreboard players operation dw.r.groom dw.bd.hall_race -= #bp_hall_race dw.sys
execute if score #bp_hall_race dw.sys matches 1 run scoreboard players display numberformat dw.r.groom dw.bd.hall_race fixed {"color":"gold","text":"1"}
execute if score #bp_hall_race dw.sys matches 2 run scoreboard players display numberformat dw.r.groom dw.bd.hall_race fixed {"color":"gold","text":"2"}
execute if score #bp_hall_race dw.sys matches 3 run scoreboard players display numberformat dw.r.groom dw.bd.hall_race fixed {"color":"gold","text":"3"}
execute if score #bp_hall_race dw.sys matches 4 run scoreboard players display numberformat dw.r.groom dw.bd.hall_race fixed {"color":"gold","text":"4"}
execute if score #bp_hall_race dw.sys matches 5 run scoreboard players display numberformat dw.r.groom dw.bd.hall_race fixed {"color":"gold","text":"5"}
