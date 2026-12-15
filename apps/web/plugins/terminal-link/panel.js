(function () {
  'use strict';
  var heading = document.createElement('h1');
  heading.textContent = 'Ticket';
  var ticket = document.createElement('p');
  document.body.append(heading, ticket);
  agora.onLink(function (text) { ticket.textContent = text; });
})();
