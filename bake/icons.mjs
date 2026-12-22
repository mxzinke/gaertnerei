// Im Browser auf der laufenden Spielseite ausführen. Liefert PNG-Daten für web/icons.
export async function makeIcons() {
  const { MESH } = await import(new URL('mesh.js', document.baseURI));
  const { gl } = window.__game;
  const part = (name, color, x = 0, y = 0, z = 0, pitch = 0, roll = 0) => {
    const s = Math.sin(pitch), c = Math.cos(pitch), a = Math.sin(roll), b = Math.cos(roll);
    return [MESH[name], [b, -a*c, a*s, x, a, b*c, -b*s, y, 0, s, c, z],
      [16,8,0].map(k => ((color >> k & 255) / 255) ** 2.2)];
  };
  const portrait = gl.icon([
    part('HEAD', 0xffc49b), part('HAIR_UNDER', 0x874125),
    part('HAT_STRAW', 0xffffff, 0, .409, -.027, -.18),
    part('TORSO', 0xfa553c, 0, -.5), part('OVERALL', 0xffffff, 0, -.5),
    part('ARM_UP', 0xfa553c, -.21, -.13, 0, 0, -.45),
    part('ARM_UP', 0xfa553c, .21, -.13, 0, 0, .45),
  ], 1024, {yaw:.36, pitch:.25, fill:.99});
  const flower = color => gl.icon([part('TULIP', color)], 512, {yaw:.37, pitch:.39});
  const pink = flower(0xff1957), yellow = flower(0xffad00);
  const out = {};
  for (const [file, size, mask] of [['icon-512',512], ['icon-192',192], ['icon-180',180], ['icon-mask-512',512,true]]) {
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = size;
    const g = canvas.getContext('2d');
    g.scale(size / 512, size / 512);
    const sky = g.createLinearGradient(0,0,0,512);
    sky.addColorStop(0,'#1ea7be'); sky.addColorStop(.59,'#9fefcd'); sky.addColorStop(1,'#73bc32');
    g.fillStyle = sky; g.fillRect(0,0,512,512);
    for (const [x,y,r,c] of [[15,466,205,'#94d945'],[438,539,269,'#56b946'],[139,659,320,'#339854']]) {
      g.fillStyle = c; g.beginPath(); g.arc(x,y,r,0,Math.PI*2); g.fill();
    }
    const draw = (img,x,y,w,a) => {
      g.save(); g.translate(x,y); g.rotate(a);
      g.drawImage(img,-w/2,-w/2,w,w); g.restore();
    };
    g.imageSmoothingQuality = 'high';
    if (mask) { g.translate(256,256); g.scale(.735,.735); g.translate(-256,-256); }
    draw(portrait,267,346,627,-.095);
    draw(yellow,492,452,354,.35);
    draw(pink,414,496,412,-.19);
    draw(pink,63,483,325,-.29);
    out[file + '.png'] = canvas.toDataURL();
  }
  return out;
}
