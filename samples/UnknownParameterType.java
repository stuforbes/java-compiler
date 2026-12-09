public class UnknownParameterType {
    public static void main(String[] args) {
        System.out.println("never compiled");
    }

    private static void aMethod(NoSuchType value) {
        System.out.println("never compiled");
    }
}
