package xol.lostinfinity.init;

public final class BlockInit {
    public static Block seastone;
    public static Block seasand;
    public static Block sandySeastone;
    public static Block heatsand;
    public static Block moltenSeastone;
    public static Block igneousSeastone;

    static {
        seastone = new BlockBasic("seastone");
        seasand = new BlockBasic("seasand");
        sandySeastone = new BlockBasic("sandy_seastone");
        heatsand = new BlockBasic("heatsand");
        moltenSeastone = new BlockBasic("molten_seastone");
        igneousSeastone = new BlockBasic("igneous_seastone");
    }
}
