function gallery:dmask_curator_curator_what
execute if score @s dw.dmask matches 0 run dialog show @s gallery:curator_curator_what__m0
execute if score @s dw.dmask matches 1 run dialog show @s gallery:curator_curator_what__m1
