package xol.lostinfinity.dimension.cartographerrealm.bot;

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
import xol.lostinfinity.dimension.util.WorldGenStructure;

public class ChunkGeneratorCartographerBot implements IChunkGenerator, ICartographerRealm {
   private final Random rand;
   private final World world;
   private Biome[] biomesForGeneration;

   public ChunkGeneratorCartographerBot(World world, long seed) {
      this.world = world;
      this.rand = new Random(seed);
   }

   public void func_185931_b(int chunkX, int chunkZ) {
      this.rand.setSeed(this.world.func_72905_C());
      long k = this.rand.nextLong() / 2L * 2L + 1L;
      long l = this.rand.nextLong() / 2L * 2L + 1L;
      this.rand.setSeed((long)chunkX * k + (long)chunkZ * l ^ this.world.func_72905_C());
      this.doGeneration(this.world, this.rand, chunkX, chunkZ);
      if (Math.abs(chunkX) <= 1 && Math.abs(chunkZ) <= 1) {
         if (chunkX == -1 && chunkZ == -1) {
            int posX = chunkX * 16;
            int posZ = chunkZ * 16;
            (new WorldGenStructure("labyrinth/labyrinth_puzzlemaster1")).func_180709_b(this.world, this.rand, new BlockPos(posX + 8, 30, posZ + 8));
         }

         if (chunkX == 0 && chunkZ == -1) {
            int posX = chunkX * 16;
            int posZ = chunkZ * 16;
            (new WorldGenStructure("labyrinth/labyrinth_puzzlemaster2")).func_180709_b(this.world, this.rand, new BlockPos(posX + 8, 30, posZ + 8));
         }

         if (chunkX == -1 && chunkZ == 0) {
            int posX = chunkX * 16;
            int posZ = chunkZ * 16;
            (new WorldGenStructure("labyrinth/labyrinth_puzzlemaster3")).func_180709_b(this.world, this.rand, new BlockPos(posX + 8, 30, posZ + 8));
         }

         if (chunkX == 0 && chunkZ == 0) {
            int posX = chunkX * 16;
            int posZ = chunkZ * 16;
            (new WorldGenStructure("labyrinth/labyrinth_puzzlemaster4")).func_180709_b(this.world, this.rand, new BlockPos(posX + 8, 30, posZ + 8));
         }
      }

   }

   public String teleRoom() {
      return "labyrinth/bottomlabcross1";
   }

   public String gateRoom() {
      return "labyrinth/bottomlabcross1";
   }

   public String[] stairsRoom() {
      String[] stairs = new String[2];
      stairs[0] = "labyrinth/bottomlabelevatortop";
      stairs[1] = "labyrinth/bottomlabelevatorbot";
      return stairs;
   }

   public String[] twoLevelRoom() {
      String[] stairs = new String[2];
      stairs[0] = "labyrinth/bottomlabelevatortop";
      stairs[1] = "labyrinth/bottomlabelevatorbot";
      return stairs;
   }

   public String connectorRoom() {
      int con_pick = this.rand.nextInt(16);
      ++con_pick;
      return "labyrinth/bottomlabcon" + con_pick;
   }

   public String crossRoom() {
      int cross_pick = this.rand.nextInt(5);
      ++cross_pick;
      return "labyrinth/bottomlabcross" + cross_pick;
   }

   public String gameRoom() {
      int game_pick = this.rand.nextInt(11);
      ++game_pick;
      return "labyrinth/bottomlabspeccross" + game_pick;
   }

   public String portalRoom() {
      int con_pick = this.rand.nextInt(16);
      ++con_pick;
      return "labyrinth/bottomlabcon" + con_pick;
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
