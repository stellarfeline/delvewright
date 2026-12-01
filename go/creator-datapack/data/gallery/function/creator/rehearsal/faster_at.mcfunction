execute store result storage dw:rehearsal arg.s int 1 run scoreboard players get #s dw.rh
function gallery:creator/rehearsal/read_sec with storage dw:rehearsal arg
scoreboard players operation #d dw.rh = #sec dw.rh
scoreboard players operation #d dw.rh *= #k20 dw.rh
scoreboard players operation #d dw.rh /= #k100 dw.rh
scoreboard players operation #d dw.rh > #k1 dw.rh
scoreboard players operation #sec dw.rh -= #d dw.rh
scoreboard players operation #sec dw.rh > #k2 dw.rh
scoreboard players operation #sec dw.rh < #k30 dw.rh
execute store result storage dw:rehearsal arg.v int 1 run scoreboard players get #sec dw.rh
function gallery:creator/rehearsal/write_sec with storage dw:rehearsal arg
