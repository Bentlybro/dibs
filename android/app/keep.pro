# Google's scanner finds its parts by name and builds them with their empty
# constructor. Without this it crashes as soon as you press Scan.
-keep class * implements com.google.firebase.components.ComponentRegistrar { <init>(); }
