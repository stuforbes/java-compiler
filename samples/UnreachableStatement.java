public class UnreachableStatement {
    public static void main(String[] args) {
        System.out.println("before return");
        return;
        System.out.println("after return");
    }
}
