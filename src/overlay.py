#!/usr/bin/python3
import json
import threading
import ctypes
import math
import time
import sys
import cairo
import gi

ctypes.CDLL("libgtk4-layer-shell.so.0")
gi.require_version("Gtk", "4.0")
gi.require_version("Gtk4LayerShell", "1.0")
gi.require_foreign("cairo")
from gi.repository import Gtk, Gdk, GLib, Gtk4LayerShell as Layer

def render_frame(c,t,width,height):
    global x, direction, phase, last
    if not cfg: return
    left,right=width*cfg["start"]/100,width*cfg["end"]/100
    if guide:
        c.save()
        c.set_source_rgba(.16,.82,.69,.24)
        c.rectangle(left,0,right-left,height)
        c.fill()
        c.set_source_rgb(.50,1,.88)
        c.set_line_width(2)
        c.rectangle(left+1,1,right-left-2,height-2)
        c.stroke()
        c.set_source_rgb(1,1,1)
        for end in (left,right-4):
            c.rectangle(end,height*.25,4,height*.5)
        c.fill()
        c.restore()
    scale=min(height/34,(right-left)/46)
    pad=21*scale
    if right-left<=2*pad: return
    dt=min(.08,t-last)
    last=t
    done=t<finish
    sleep=not (count or attention or done)
    x=max(left+pad,min(right-pad,x))
    if sleep:
        x=left+pad
        direction=1
    moving=count and not attention
    if moving:
        speed=1.55 if count>1 else 1
        phase+=dt*10.4*speed
        x+=direction*dt*49*speed*scale
        if x>=right-pad or x<=left+pad:
            direction*=-1
            x=max(left+pad,min(right-pad,x))
    step=math.sin(phase) if moving else 0
    wave=int(attention=="wait")
    c.save()
    c.rectangle(left,0,right-left,height)
    c.clip()
    c.translate(x,height*.955)
    c.scale(direction*.235*scale,(.244 if done else .305)*scale)
    if done: c.translate(0,-25*abs(math.sin((finish-t)*math.pi/.525)))
    draw_pet(c,t,step,sleep,wave,attention,direction)
    c.restore()

guide=False
cfg=None
x=phase=last=finish=count=0
direction=1
attention=""
loop=GLib.MainLoop()
win=None
area=None
def update(config,status):
    global win,area,cfg,count,attention,finish,guide
    guide=status.get("guide",False)
    reposition=not cfg or any(cfg[k]!=config[k] for k in ("monitor","height","bottom","offset"))
    cfg=config
    if reposition:
        if win: win.destroy()
        win=Gtk.Window()
        Layer.init_for_window(win)
        Layer.set_namespace(win,"taskbar-pets")
        Layer.set_layer(win,Layer.Layer.OVERLAY)
        Layer.set_keyboard_mode(win,Layer.KeyboardMode.NONE)
        Layer.set_exclusive_zone(win,-1)
        display=Gdk.Display.get_default()
        monitor=display.get_monitors().get_item(cfg["monitor"])
        if monitor: Layer.set_monitor(win,monitor)
        edge=Layer.Edge.BOTTOM if cfg["bottom"] else Layer.Edge.TOP
        for anchor in (Layer.Edge.LEFT,Layer.Edge.RIGHT,edge):
            Layer.set_anchor(win,anchor,True)
        Layer.set_margin(win,edge,cfg["offset"])
        win.set_decorated(False)
        win.set_default_size(1,cfg["height"])
        win.connect("realize",lambda w:w.get_surface().set_input_region(cairo.Region()))
        area=Gtk.DrawingArea()
        area.set_draw_func(lambda a,c,w,h:render_frame(c,time.monotonic(),w,h))
        win.set_child(area)
        win.present()
    n=status["count"]
    attention=status["attention"]
    if count and not n: finish=time.monotonic()+1.05
    if n or attention: finish=0
    count=n
    area.queue_draw()

def listen():
    for line in sys.stdin:
        GLib.idle_add(update,*json.loads(line))
    GLib.idle_add(loop.quit)

def frame():
    if area: area.queue_draw()
    GLib.timeout_add(33 if count or attention or time.monotonic()<finish else 160,frame)
    return False

css=Gtk.CssProvider()
css.load_from_string("window { background: transparent; box-shadow: none; }")
Gtk.StyleContext.add_provider_for_display(Gdk.Display.get_default(),css,800)
threading.Thread(target=listen,daemon=True).start()
frame()
loop.run()
