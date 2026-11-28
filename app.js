// RuneRooms website — tiny bits of interactivity.
document.getElementById("year").textContent = new Date().getFullYear();

// Smooth-scroll for in-page nav links.
document.querySelectorAll('a[href^="#"]').forEach(function (link) {
  link.addEventListener("click", function (event) {
    var target = document.querySelector(link.getAttribute("href"));
    if (target) {
      event.preventDefault();
      target.scrollIntoView({ behavior: "smooth" });
    }
  });
});
