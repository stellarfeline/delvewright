execute unless score @s dw.cs_id matches 1.. run scoreboard players add #cs_ids dw.sys 1
execute unless score @s dw.cs_id matches 1.. run scoreboard players operation @s dw.cs_id = #cs_ids dw.sys
execute store result storage dw:cs who.id int 1 run scoreboard players get @s dw.cs_id
function gallery:cs_save_at with storage dw:cs who
scoreboard players set @s dw.cs_saved 1
