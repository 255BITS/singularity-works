// Rasterise the dedicated camera's vector output with the desktop's SVG backend.
imports.gi.versions.Rsvg = '2.0';
const Rsvg = imports.gi.Rsvg;
for(const name of ['icon','portrait','wide','hero']){
    const path = 'target/art/'+name;
    const image = Rsvg.Handle.new_from_file(path+'.svg').get_pixbuf();
    image.savev(path+'.png', 'png', [], []);
}
