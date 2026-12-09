public class MethodInvocationWithObjectParameter {
    public static void main(String[] args) {
        aMethod("an argument");
    }

    private static void aMethod(String value) {
        System.out.println("a method with an object parameter");
    }
}
