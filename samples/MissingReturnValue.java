public class MissingReturnValue {
    public static void main(String[] args) {
        System.out.println("a missing return value");
    }

    private static int aMethod() {
        return;
    }
}
