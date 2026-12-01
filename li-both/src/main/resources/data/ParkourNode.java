package xol.lostinfinity.dimension.data;

public class ParkourNode {
   private int height = 0;
   private boolean visited = false;
   private int x = 0;
   private int z = 0;

   public ParkourNode(int x, int z) {
      this.x = x;
      this.z = z;
   }

   public int getHeight() {
      return this.height;
   }

   public void setHeight(int height) {
      this.height = height;
   }

   public boolean isVisited() {
      return this.visited;
   }

   public void setVisited(boolean visited) {
      this.visited = visited;
   }

   public boolean isNeighbour(ParkourNode node) {
      if (this.getDistance(node) < (double)1.5F) {
         return false;
      } else if (this.height >= node.height) {
         return this.getDistance(node) <= (double)4.0F;
      } else if (this.height + 1 == node.height) {
         return this.getDistance(node) <= (double)3.0F;
      } else {
         return false;
      }
   }

   public double getDistance(ParkourNode node) {
      return Math.sqrt(Math.pow((double)(this.x - node.x), (double)2.0F) + Math.pow((double)(this.z - node.z), (double)2.0F));
   }

   public int getX() {
      return this.x;
   }

   public void setX(int x) {
      this.x = x;
   }

   public int getZ() {
      return this.z;
   }

   public void setZ(int z) {
      this.z = z;
   }
}
