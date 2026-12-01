package xol.lostinfinity.dimension.data;

import java.util.function.Function;
import net.minecraft.util.math.BlockPos;

public class FlightCurve {
   public static double a = (double)1.0F;
   public static double b = (double)1.0F;
   public static double c = (double)1.0F;
   public static double p = (double)2.0F;
   public static double q = (double)3.0F;
   private double moveSpeed;
   private Function<Double, Double> xFunction;
   private Function<Double, Double> yFunction;
   private Function<Double, Double> zFunction;
   private Function<Double[], Double> slopeFunction;
   private Function<Double, Double> xslopeFunction;
   private Function<Double, Double> yslopeFunction;
   private Function<Double, Double> zslopeFunction;

   public static void main(String[] args) {
      FlightCurve f = new FlightCurve(new BlockPos(3, 4, 10), new BlockPos(0, 0, 4), (double)5.0F);

      for(double t = (double)0.0F; t < (double)1.0F; t += 0.1) {
         System.out.println(String.format("x:%f y:%f z%f", f.getXVelocity(t), f.getYVelocity(t), f.getZVelocity(t)));
      }

   }

   public FlightCurve(BlockPos start, BlockPos finish, double moveSpeed) {
      this.moveSpeed = moveSpeed;
      final double x0 = (double)start.func_177958_n();
      final double x1 = (double)finish.func_177958_n();
      final double y0 = (double)start.func_177956_o();
      final double y1 = (double)finish.func_177956_o();
      final double z0 = (double)start.func_177952_p();
      final double z1 = (double)finish.func_177952_p();
      this.slopeFunction = new Function<Double[], Double>() {
         public Double apply(Double[] values) {
            double f0 = values[0];
            double f1 = values[1];
            double t0 = values[2];
            double t1 = values[3];
            double t = values[4];
            double a = (f1 - f0) / (t1 - t0);
            double b = f0 - a * t0;
            return a * t + b;
         }
      };
      this.xslopeFunction = new Function<Double, Double>() {
         public Double apply(Double t) {
            Double[] Values = new Double[]{x0, x1, (double)0.0F, (double)1.0F, t};
            return (Double)FlightCurve.this.slopeFunction.apply(Values);
         }
      };
      this.yslopeFunction = new Function<Double, Double>() {
         public Double apply(Double t) {
            Double[] Values = new Double[]{y0, y1, (double)0.0F, (double)1.0F, t};
            return (Double)FlightCurve.this.slopeFunction.apply(Values);
         }
      };
      this.zslopeFunction = new Function<Double, Double>() {
         public Double apply(Double t) {
            Double[] Values = new Double[]{z0, z1, (double)0.0F, (double)1.0F, t};
            return (Double)FlightCurve.this.slopeFunction.apply(Values);
         }
      };
      this.xFunction = new Function<Double, Double>() {
         public Double apply(Double t) {
            return (Double)FlightCurve.this.xslopeFunction.apply(t);
         }
      };
      this.yFunction = new Function<Double, Double>() {
         public Double apply(Double t) {
            return 3.6105 * Math.pow(t, (double)3.0F) - 5.9498 * Math.pow(t, (double)2.0F) + 2.3644 * t + 0.0187;
         }
      };
      this.zFunction = new Function<Double, Double>() {
         public Double apply(Double t) {
            return (Double)FlightCurve.this.zslopeFunction.apply(t);
         }
      };
   }

   public double getMoveSpeed() {
      return this.moveSpeed;
   }

   public void setMoveSpeed(double speed) {
      this.moveSpeed = speed;
   }

   public double getXVelocity(double t) {
      return -((Double)this.xFunction.apply(t) - (Double)this.xFunction.apply(t + 0.01)) / 0.01;
   }

   public double getYVelocity(double t) {
      return -((Double)this.yFunction.apply(t) - (Double)this.yFunction.apply(t + 0.01)) / 0.01;
   }

   public double getZVelocity(double t) {
      return -((Double)this.zFunction.apply(t) - (Double)this.zFunction.apply(t + 0.01)) / 0.01;
   }
}
