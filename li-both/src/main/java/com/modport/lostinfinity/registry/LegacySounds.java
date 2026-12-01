package com.modport.lostinfinity.registry;

import java.util.HashMap;
import java.util.Locale;
import java.util.Map;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.sounds.SoundEvent;

public final class LegacySounds {
    private static Map<String, SoundEvent> byConstant;

    private LegacySounds() {}

    public static SoundEvent vanilla(String constant) {
        if (byConstant == null) {
            Map<String, SoundEvent> map = new HashMap<>();
            for (var entry : BuiltInRegistries.SOUND_EVENT.entrySet()) {
                if (!"minecraft".equals(entry.getKey().location().getNamespace())) continue;
                map.put(entry.getKey().location().getPath().replace('.', '_').toUpperCase(Locale.ROOT), entry.getValue());
            }
            byConstant = map;
        }
        return byConstant.get(constant);
    }
}
