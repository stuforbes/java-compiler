public class ValueReturnedFromVoidMethod {
    public static void main(String[] args) {
        System.out.println("a value returned from a void method");
    }

    private static void aMethod() {
        return 5;
    }
}
