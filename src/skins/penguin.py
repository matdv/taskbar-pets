def draw_pet(c,t,step,sleep,wave,attention,direction):
    c.save()
    def oval(x,y,w,h,color,angle=0):
        c.save()
        c.translate(x,y)
        c.rotate(angle)
        c.scale(w,h)
        c.arc(0,0,1,0,math.tau)
        c.set_source_rgb(*[int(color[i:i+2],16)/255 for i in (0,2,4)])
        c.fill()
        c.restore()
    ink, black, snow = '000000','111111','fffdf3'
    for side in (-1,1):
        lift = max(0,side*step)
        a = side * (13+7*step)
        oval(a,-7-lift*7,14,7,ink,-.28*lift)
        oval(a,-7-lift*7,12,5,'ffae36',-.28*lift)
    c.translate(0,-48-4*abs(step)-wave*3)
    if sleep:
        c.translate(0,9+2*math.sin(2*t))
        c.scale(1,.82)
        c.rotate(.12)
    c.rotate(step*.095)
    oval(32,10,9,19,ink,-.44+.24*step)
    oval(0,8,36,35,ink)
    oval(3,10,31,30,'dedede')
    oval(5,8,29,28,snow)
    c.save()
    if attention=="thinking":
        c.translate(0,-2)
        c.rotate(-.16+.065*math.sin(3*t))
    oval(0,-14,39,35,ink)
    oval(0,-16,36,31,black)
    oval(-7,-8,20,22,snow)
    oval(17,-8,18,22,snow)
    oval(5,1,23,17,snow)
    for i in (-1,1):
        eye=6+15*i
        oval(6+22*i,-3,6,3.8,'ff9c99')
        if sleep or attention=="error" or t%4.3 < .14:
            oval(eye,-12,5,1.3,ink)
        else:
            if attention=="thinking": eye+=3
            oval(eye,-16 if attention=="thinking" else -13,5.6,7,'070707')
            oval(eye-1.6,-18.5 if attention=="thinking" else -15.5,2.1,2.2,'ffffff')
    oval(7,-4,8,5,'eb7421')
    oval(7,-5.5,7.7,3.8,'ffc347')
    c.restore()
    if attention=="thinking":
        for j in range(3):
            oval(39+12*j,-30-6*math.sin(6*t-j),4.5,4.5,"ffd260")
    elif sleep or attention:
        c.save()
        c.set_source_rgb(1,.81,.3)
        if attention=="wait":
            c.translate(0,5*math.sin(t*7))
            c.select_font_face("sans",cairo.FONT_SLANT_NORMAL,cairo.FONT_WEIGHT_BOLD)
        c.set_font_size(39 if attention=="wait" else 33)
        c.move_to(36,-24)
        if direction<0:
            c.scale(-1,1)
            c.move_to(-57,-24)
        c.show_text("z" if sleep else "!" if attention=="error" else "?")
        if sleep:
            c.set_font_size(24)
            c.move_to(55 if direction>0 else -72,-40)
            c.show_text("z")
        c.restore()
    c.save()
    c.translate(-27,4)
    c.rotate(.42+.35*step+wave*(1.68+.34*math.sin(14*t)))
    oval(0,11,10,20,ink)
    oval(1,9,7,17,black)
    c.restore()
    c.restore()
