public class FinalVariableReassignment {
    public static void main(String[] args) {
        final String message = "first value";
        message = "second value";
        System.out.println(message);
    }
}
