scoreboard players set #party dw.os_stand_at_the_arrival 1
tellraw @a {"color":"gray","fallback":"Objective lapsed: %s","translate":"delve.gallery.delvewright.ui.limit.lapsed","with":[{"color":"white","fallback":"Look back from the entry","translate":"delve.gallery.obj.the-reliquary.stand-at-the-arrival.title"}]}
function gallery:check_q_the_reliquary
