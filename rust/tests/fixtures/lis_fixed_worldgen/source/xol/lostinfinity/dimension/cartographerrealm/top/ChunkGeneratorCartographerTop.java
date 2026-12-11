package xol.lostinfinity.dimension.cartographerrealm.top;

import java.util.List;
import java.util.Random;
import net.minecraft.entity.EnumCreatureType;
import net.minecraft.util.math.BlockPos;
import net.minecraft.world.World;
import net.minecraft.world.biome.Biome;
import net.minecraft.world.chunk.Chunk;
import net.minecraft.world.chunk.ChunkPrimer;
import net.minecraft.world.gen.IChunkGenerator;
import xol.lostinfinity.dimension.cartographerrealm.ICartographerRealm;

public class ChunkGeneratorCartographerTop implements IChunkGenerator, ICartographerRealm {
   private final Random rand;
   private final World world;
   private Biome[] biomesForGeneration;

   public ChunkGeneratorCartographerTop(World world, long seed) {
      this.world = world;
      this.rand = new Random(seed);
   }

   public void func_185931_b(int chunkX, int chunkZ) {
      this.rand.setSeed(this.world.func_72905_C());
      long k = this.rand.nextLong() / 2L * 2L + 1L;
      long l = this.rand.nextLong() / 2L * 2L + 1L;
      this.rand.setSeed((long)chunkX * k + (long)chunkZ * l ^ this.world.func_72905_C());
      this.doGeneration(this.world, this.rand, chunkX, chunkZ);
   }

   private String randomLowerConnector() {
      int con_pick = this.rand.nextInt(16);
      ++con_pick;
      return "labyrinth/lowerlabcon" + con_pick;
   }

   private String randomLowerCross() {
      int cross_pick = this.rand.nextInt(6);
      ++cross_pick;
      return "labyrinth/lowerlabcross" + cross_pick;
   }

   private String randomLowSpecCross() {
      int cross_pick = this.rand.nextInt(12);
      ++cross_pick;
      return "labyrinth/lowerlabspeccross" + cross_pick;
   }

   public String teleRoom() {
      return "labyrinth/labteleroom";
   }

   public String gateRoom() {
      return "labyrinth/labgateroom";
   }

   public String[] stairsRoom() {
      String[] stairs = new String[2];
      int style = this.rand.nextInt(2);
      ++style;
      stairs[0] = "labyrinth/labelevatortop" + style;
      stairs[1] = "labyrinth/labelevatorbase" + style;
      return stairs;
   }

   public String[] twoLevelRoom() {
      String[] room = new String[2];
      int game_pick = this.rand.nextInt(3);
      ++game_pick;
      room[0] = "labyrinth/labaspectroom";
      room[1] = "labyrinth/labgameroom" + game_pick;
      return room;
   }

   public String connectorRoom() {
      int con_pick = this.rand.nextInt(16);
      ++con_pick;
      return "labyrinth/labconnector" + con_pick;
   }

   public String crossRoom() {
      int cross_pick = this.rand.nextInt(8);
      ++cross_pick;
      return "labyrinth/labcross" + cross_pick;
   }

   public String gameRoom() {
      int cross_pick = this.rand.nextInt(13);
      ++cross_pick;
      return "labyrinth/labspeccross" + cross_pick;
   }

   public String portalRoom() {
      return "labyrinth/labportal";
   }

   public Chunk func_185932_a(int x, int z) {
      this.rand.setSeed((long)x * 341873128712L + (long)z * 132897987541L);
      this.biomesForGeneration = this.world.func_72959_q().func_76933_b(this.biomesForGeneration, x * 16, z * 16, 16, 16);
      ChunkPrimer primer = new ChunkPrimer();
      Chunk chunk = new Chunk(this.world, primer, x, z);
      byte[] abyte = chunk.func_76605_m();

      for(int i = 0; i < abyte.length; ++i) {
         abyte[i] = (byte)Biome.func_185362_a(this.biomesForGeneration[i]);
      }

      chunk.func_76603_b();
      return chunk;
   }

   public List<Biome.SpawnListEntry> func_177458_a(EnumCreatureType creatureType, BlockPos pos) {
      return null;
   }

   public boolean func_185933_a(Chunk chunkIn, int chunkX, int chunkZ) {
      return false;
   }

   public void func_180514_a(Chunk p_180514_1_, int x, int z) {
   }

   public boolean func_193414_a(World worldIn, String structureName, BlockPos pos) {
      return false;
   }

   public BlockPos func_180513_a(World worldIn, String structureName, BlockPos position, boolean findUnexplored) {
      return null;
   }
}
