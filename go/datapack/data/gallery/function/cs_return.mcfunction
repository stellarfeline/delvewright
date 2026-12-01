execute store result storage dw:cs who.id int 1 run scoreboard players get @s dw.cs_id
function gallery:cs_return_at with storage dw:cs who
scoreboard players reset @s dw.cs_saved
