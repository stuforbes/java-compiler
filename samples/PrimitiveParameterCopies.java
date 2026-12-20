public class PrimitiveParameterCopies {
    public static void main(String[] args) {
        System.out.println("primitive parameters copied to locals");
    }

    private static void aMethod(byte b, char c, short s, int i, long l, float f, double d) {
        byte bCopy = b;
        char cCopy = c;
        short sCopy = s;
        int iCopy = i;
        long lCopy = l;
        float fCopy = f;
        double dCopy = d;
    }
}
