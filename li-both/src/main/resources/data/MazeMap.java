package xol.lostinfinity.dimension.data;

import java.util.ArrayList;
import java.util.List;
import java.util.Random;
import java.util.Stack;

public class MazeMap {
   private MazeNode[][] map;
   private List<MazeNode> remaining_nodes = new ArrayList();
   private Random rand = new Random();
   private static int startx = 0;
   private static int startz = 0;
   private static int wallPercent = 25;
   private static int triggerPercent = 4;
   private int numColumns;
   private int numRows;

   public MazeMap(int col, int row) {
      int min = 1;
      int max = 100;
      this.map = new MazeNode[col][row];
      this.numColumns = col;
      this.numRows = row;

      for(int cnum = 0; cnum < col; ++cnum) {
         for(int rnum = 0; rnum < row; ++rnum) {
            int y = 0;
            MazeNode node;
            if (cnum % 2 == 0) {
               if (rnum % 2 == 0) {
                  node = new MazeNode("path", cnum, y, rnum);
               } else {
                  node = new MazeNode("wall", cnum, y, rnum);
               }
            } else if (rnum % 2 == 0) {
               node = new MazeNode("wall", cnum, y, rnum);
            } else {
               node = new MazeNode("path", cnum, y, rnum);
            }

            this.map[cnum][rnum] = node;
         }
      }

      this.drawMap();
   }

   private void drawMap() {
      MazeNode startNode = this.getNodeAtLocation(startx, startz);
      int width = this.numColumns;
      int height = this.numRows;
      startNode.setVisited();
      Stack<MazeNode> pathStack = new Stack();
      pathStack.push(startNode);

      while(!pathStack.empty()) {
         MazeNode cell = (MazeNode)pathStack.pop();
         List<MazeNode> neighbours = cell.getNeighbours(this);
         if (!neighbours.isEmpty()) {
            int randIdx = (int)(Math.random() * (double)neighbours.size());

            for(int i = 0; i < neighbours.size(); ++i) {
               MazeNode neighbour = (MazeNode)neighbours.get(i);
               MazeNode wall = cell.connect(neighbour, this);
               wall.setType("path");
               wall.setVisited();
               neighbour.setType("path");
               neighbour.setVisited();
               if (i != randIdx) {
                  pathStack.push(neighbour);
               }
            }

            pathStack.push(neighbours.get(randIdx));
         }
      }

      for(int i = 0; i < width; ++i) {
         for(int j = 0; j < height; ++j) {
            int randInt = (int)(Math.random() * (double)100.0F);
            MazeNode node = this.getNodeAtLocation(i, j);
            if (randInt < 4 && node.isVisited()) {
               node.setType("trigger");
            }
         }
      }

   }

   public MazeNode getNodeAtLocation(int col, int row) {
      return col >= 0 && row >= 0 && col < this.numColumns && row < this.numRows ? this.map[col][row] : null;
   }
}
