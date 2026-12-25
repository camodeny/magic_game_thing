// The name over each glade's outer gate. Each name is a layer of its own, so that from far away, where the smallest
// versions of the picture are used, none takes on the colours of its neighbour. aData0.x = layer.
VARYING highp vec3 vUv;

#ifdef VERTEX
void main() {
  vUv = vec3(aUv, aData0.x);
  gl_Position = project(place(aPos));
}
#else
void main() {
  color = texture(uTex0, vUv);
  color.rgb = fogged(color.rgb);
}
#endif
